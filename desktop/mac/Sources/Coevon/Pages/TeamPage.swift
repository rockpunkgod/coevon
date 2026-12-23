// Agents working as a team: who is on it, what each may do and whom each hands work to; and what a run did, round by round,
// up to the person's own yes before anything reaches their branch.

import CoevonCore
import Foundation

@MainActor private func press(_ key: String, _ act: @escaping () -> Void) -> Button { Kit.secondary("", Team.say(key), act) }

@MainActor final class TeamPage {
    private struct Work {
        var draft: JSON?
        var saved: JSON?
        var state = JSON.null
        var issues: [JSON] = []
        var project = ""
        var member: Int?
        var edge: Int?
        var isDirty = false

        var members: [JSON] { draft?["members"].array ?? [] }
        var edges: [JSON] { draft?["edges"].array ?? [] }
    }

    let root: View
    private let head = Keyed()
    private let parts = Leaves()
    private let intro = Keyed(12)
    private let tools = Keyed()
    private let runs = TeamRuns()
    private let problems = col(4)
    private let picture = TeamPicture()
    private let editor = col(8)
    private let beside: Beside
    private var work = Work()
    private var showsRuns = false
    private var isBusy = false
    private var shown = ""
    /// The words under each field of the editor, by the place in the configuration it writes.
    private var errors: [(path: String, label: Label)] = []
    private lazy var checkSoon = Delay(350) { [weak self] in go { await self?.validate(save: false) } }

    init() {
        beside = Beside(col(10, tools.root, Kit.scrollCode(picture.root)).grow(), editor, width: 310, gap: 16, least: 800)
        parts.add(Kit.pageBody(col(12, intro.root, problems, beside), 1200), named: "config")
        parts.add(Kit.pageBody(runs.root, 960), named: "runs")
        root = col(0, head.root, parts.growDown())
        picture.picked = { [weak self] member, edge in self?.pick(member: member, edge: edge) }
    }
    func opened() { refresh() }
    func showRuns() {
        showsRuns = true
        refresh()
    }
    func refresh() {
        let project = app.project?.repo ?? ""
        if work.project != project {
            work = Work()
            (work.project, work.member) = (project, 0)
        }
        work.state = app.host.raw("team")
        guard app.hasTeam else { return }
        let onRuns = showsRuns
        head.show([Item("head", version(onRuns)) { [weak self] in
            let tabs = Forms.tabs([Team.say("config"), Team.say("runs")], onRuns ? 1 : 0) { i in
                self?.showsRuns = i == 1
                later { self?.refresh() }
            }
            return Kit.pageHead(onRuns ? 960 : 1200, tabs)
        }])
        parts.show(onRuns ? "runs" : "config")
        if onRuns { return runs.show(work.state) }

        let config = work.state["config"].object.map(JSON.object)
        let isNew = !work.isDirty && config != work.saved
        if isNew {
            work.issues = work.state["issues"].array ?? []
            (work.draft, work.saved) = (config, config)
        }
        // Colours and words change with the theme and the language.
        let look = version(isDark)
        if shown != look || isNew {
            shown = look
            render()
        }
    }

    // MARK: What is asked of the whole page

    private func render() {
        intro.show([Item("intro", version()) { [weak self] in
            let templates = [
                ("planImplementReview", "template-plan"), ("leadTwoWorkers", "template-lead"), ("crossReview", "template-cross"),
                ("solo", "template-solo"),
            ].map { key, words in
                press(words) {
                    go {
                        guard await app.confirm(Team.say("replace"), Team.say("replace-said"), Team.say("apply")) else { return }
                        await self?.replace("teamTemplate", ["template": .string(key)])
                    }
                }
            }
            return col(
                12, Kit.hint(Team.say("project-storage")), Kit.hint(Team.say("template")), wrap(templates),
                wrap(
                    press("import") { go { await self?.bringIn() } }, press("export") { go { await self?.writeOut() } },
                    press("save") { go { await self?.validate(save: true) } },
                    press("validate") { go { await self?.validate(save: false) } }))
        }])
        tools.show([Item("tools", version()) { [weak self] in
            wrap(press("add-member") { self?.addMember() }, press("add-edge") { self?.addEdge() })
        }])
        beside.isVisible = work.draft != nil
        redraw()
    }
    private func redraw() {
        draw()
        edit()
        showIssues()
    }
    private func draw() { picture.show(work.draft ?? .null, issues: work.issues, member: work.member, edge: work.edge) }
    private func pick(member: Int?, edge: Int?) {
        (work.member, work.edge) = (member, edge)
        redraw()
    }
    /// Changes the draft. `again` when what is shown beside it depends on the change.
    private func change(again: Bool, _ act: (inout Work) -> Void) {
        act(&work)
        work.isDirty = true
        // After the control that changed has finished with it.
        if again { later { [weak self] in self?.redraw() } }
        checkSoon.restart()
    }
    private func set(_ list: String, _ at: Int, again: Bool, _ act: (inout JSON) -> Void) {
        change(again: again) { w in
            guard var all = w.draft?[list].array, all.indices.contains(at) else { return }
            act(&all[at])
            w.draft?[list] = .array(all)
        }
    }

    // MARK: The chosen member or relation

    private func put(_ path: String, _ control: View) {
        editor.add(control)
        let e = Kit.tone("danger", "").visible(false)
        editor.add(e)
        errors.append((path, e))
    }
    private func edit() {
        editor.clear()
        errors = []
        if let i = work.member, work.members.indices.contains(i) {
            edit(member: i, work.members[i])
        } else if let i = work.edge, work.edges.indices.contains(i) {
            edit(relation: i, work.edges[i])
        }
    }
    private func edit(member i: Int, _ m: JSON) {
        func path(_ key: String) -> String { "members[\(i)].\(key)" }
        func set(_ again: Bool, _ act: @escaping (inout JSON, String) -> Void) -> (String) -> Void {
            { [weak self] v in self?.set("members", i, again: again) { act(&$0, v) } }
        }
        func line(_ key: String, _ words: String, _ act: @escaping (inout JSON, String) -> Void) {
            let (e, told) = (Field(words), set(false, act))
            e.onChange { [weak e] in if let e { told(e.text) } }
            put(path(key), Kit.field(Team.say(key), e))
        }
        func area(_ key: String, _ words: String, _ act: @escaping (inout JSON, String) -> Void) {
            let (a, told) = (Area(words, least: 54, most: 160), set(false, act))
            a.onChange { [weak a] in if let a { told(a.text) } }
            put(path(key), Kit.field(Team.say(key), a))
        }
        func pick(_ key: String, _ options: [(String, String)], _ act: @escaping (inout JSON, String) -> Void) {
            put(path(key), Forms.pick(Team.say(key), options, m.text(key), set(true, act)))
        }
        editor.add(Kit.title(Team.say("member")))
        line("name", Team.name(m)) { $0["name"] = .string($1) }
        area("role", Team.role(m)) { $0["role"] = .string($1) }
        pick("client", ["codex", "claude", "antigravity"].map { ($0, Team.client($0)) }) { m, v in
            m["client"] = .string(v)
            if v != "codex" { m["permission"] = "ro" }
            m["model"] = v == "claude" ? "claude-opus-5-5" : v == "antigravity" ? "gemini-4-neon-high" : "default"
            m["effort"] = "default"
        }
        let client = m.text("client")
        let catalog = client == "antigravity" ? "gemini" : client
        var models = work.state["models"].strings(catalog)
        if !models.contains(m.text("model")) { models.append(m.text("model")) }
        pick("model", models.map { ($0, $0 == "default" ? Team.say("default") : $0) }) { m, v in
            m["model"] = .string(v)
            m["effort"] = "default"
        }
        let known = work.state["modelEfforts"][catalog].strings(m.text("model")).map { $0.isEmpty ? "default" : $0 }
        let efforts = known.isEmpty ? ["default", "low", "medium", "high", "xhigh"] : known
        pick("effort", efforts.map { ($0, $0 == "default" ? Team.say("default") : Kit.effortName($0)) }) { $0["effort"] = .string($1) }
        // Only Codex can be held to its files here, so the others look and do not write.
        pick("permission", (client == "codex" ? ["ro", "ws"] : ["ro"]).map { ($0, Team.say($0)) }) { $0["permission"] = .string($1) }
        if client != "codex" { editor.add(Kit.hint(Team.say("read-only-reason"))) }
        for key in ["allow", "deny"] {
            area(key, m.strings(key).joined(separator: "\n")) { m, v in
                m[key] = JSON(v.split(whereSeparator: \.isNewline).map { String($0).trimmed }.filter { !$0.isEmpty })
            }
        }
        let scope = press("map-scope") { [weak self] in
            guard let files = app.data?.scopeFiles(app.sel) else { return }
            self?.set("members", i, again: true) { $0["allow"] = JSON(files) }
        }
        editor.add(scope.sensitive(app.data != nil && !app.sel.isEmpty))
        for key in ["maxSeconds", "maxTokens", "maxActions"] {
            line(key, m[key].word) { m, v in
                let v = v.trimmed
                m[key] = UInt(v).flatMap { Int(exactly: $0) }.map(JSON.int) ?? (v.isEmpty && key != "maxSeconds" ? .null : 0)
            }
        }
        let review = Check()
        review.child = Kit.text(Team.say("require-review"))
        review.isOn = m["requireReview"] == true
        review.whenToggled { [weak self, weak review] in
            if let review { self?.set("members", i, again: false) { $0["requireReview"] = .bool(review.isOn) } }
        }
        put(path("requireReview"), review)
        let id = m.text("id")
        editor.add(wrap(
            press("set-entry") { [weak self] in self?.change(again: true) { $0.draft?["entry"] = .string(id) } },
            press("delete-member") { [weak self] in
                self?.change(again: true) { w in
                    var members = w.members
                    guard members.indices.contains(i) else { return }
                    members.remove(at: i)
                    let edges = w.edges.filter { $0.text("from") != id && $0.text("to") != id }
                    w.draft?["edges"] = .array(edges)
                    w.draft?["members"] = .array(members)
                    w.member = members.isEmpty ? nil : min(i, members.count - 1)
                }
            }))
    }
    private func edit(relation i: Int, _ e: JSON) {
        editor.add(Kit.title(Team.say("relation")))
        let people = work.members.map { ($0.text("id"), Team.name($0)) }
        let kinds = ["assign", "handoff", "review", "rework"].map { ($0, Team.say($0)) }
        for (key, words, options) in [("from", "from", people), ("to", "to", people), ("kind", "relation", kinds)] {
            put("edges[\(i)].\(key)", Forms.pick(Team.say(words), options, e.text(key)) { [weak self] v in
                self?.set("edges", i, again: true) { $0[key] = .string(v) }
            })
        }
        editor.add(wrap(
            press("reverse") { [weak self] in
                self?.set("edges", i, again: true) { ($0["from"], $0["to"]) = ($0["to"], $0["from"]) }
            },
            press("delete-edge") { [weak self] in
                self?.change(again: true) { w in
                    var edges = w.edges
                    if edges.indices.contains(i) { edges.remove(at: i) }
                    w.draft?["edges"] = .array(edges)
                    w.edge = nil
                }
            }))
    }
    private func addMember() {
        guard work.draft != nil else { return }
        let id = UUID().uuidString.replacingOccurrences(of: "-", with: "").lowercased()
        let new: JSON = [
            "id": .string(id), "name": .string(Team.say("member")), "role": .string(Team.say("member")), "client": "codex",
            "model": "default", "effort": "default", "permission": "ro", "allow": [], "deny": [], "includeDiff": true,
            "resumeRework": true, "requireReview": false, "maxSeconds": 600, "maxActions": nil,
        ]
        change(again: true) { w in
            let all = w.members + [new]
            w.draft?["members"] = .array(all)
            (w.member, w.edge) = (w.members.count - 1, nil)
        }
    }
    private func addEdge() {
        let ids = work.members.prefix(2).map { $0["id"] }
        guard ids.count == 2 else { return }
        change(again: true) { w in
            let all = w.edges + [["from": ids[0], "to": ids[1], "kind": "assign"]]
            w.draft?["edges"] = .array(all)
            (w.edge, w.member) = (w.edges.count - 1, nil)
        }
    }

    // MARK: What is wrong with it

    private func showIssues() {
        problems.clear()
        let failed = work.state.text("error")
        if !failed.isEmpty { problems.add(Kit.tone("danger", Team.error(failed))) }
        errors.forEach { $0.label.isVisible = false }
        for i in work.issues {
            let (path, said, members) = (i.text("path"), Team.issue(i.text("reason")), work.members)
            let whose = Team.issueMember(path).flatMap { members.indices.contains($0) ? Team.name(members[$0]) : nil }
            problems.add(Kit.tone("danger", "\(whose ?? Team.say("config")) · \(said)"))
            for (p, label) in errors where path == p || path.hasPrefix(p + "[") || path == p.prefix(while: { $0 != "." }) {
                label.text = said
                label.isVisible = true
            }
        }
    }
    private func validate(save: Bool) async {
        checkSoon.stop()
        guard let draft = work.draft, !isBusy, app.hasTeam else { return }
        let project = work.project
        guard let reply = await app.call("teamValidate", ["config": draft]), work.project == project, work.draft == draft else { return }
        work.issues = reply["issues"].array ?? []
        draw()
        showIssues()
        if save, work.issues.isEmpty { await replace("teamSave", ["config": draft]) }
    }
    private func replace(_ method: String, _ params: JSON) async {
        if isBusy { return }
        isBusy = true
        defer { isBusy = false }
        let project = work.project
        guard let reply = await app.call(method, params) else {
            work.issues = app.host.raw("team")["issues"].array ?? []
            return showIssues()
        }
        guard reply["config"].object != nil, work.project == project else { return }
        let config = reply["config"]
        work.issues = reply["issues"].array ?? []
        (work.draft, work.saved, work.isDirty, work.member, work.edge) = (config, config, false, 0, nil)
        render()
        if method == "teamSave" { app.message(Team.say("saved")) }
    }

    // MARK: Files

    private func bringIn() async {
        guard let path = await app.pickFile(Team.say("import"), kinds: ["json"]),
            await app.confirm(Team.say("replace"), Team.say("replace-said"), Team.say("import"))
        else { return }
        guard let text = try? String(contentsOfFile: path, encoding: .utf8) else {
            return app.message(Team.say("file-error"), problem: true)
        }
        await replace("teamImport", ["text": .string(text)])
    }
    private func writeOut() async {
        if work.isDirty { return app.message(Team.say("save-before-export"), problem: true) }
        guard let path = await app.pickFile(Team.say("export"), kinds: ["json"], saveAs: "team.json"),
            let text = await app.call("teamExport")
        else { return }
        do { try (text.string ?? "").write(toFile: path, atomically: true, encoding: .utf8) } catch {
            app.message(Team.say("file-error"), problem: true)
        }
    }

    // MARK: Handing work over

    /// Hands an order to the team, after the person has seen who would work on it and what it costs.
    static func send(_ order: String) async {
        let repo = app.project?.repo
        guard let config = await app.call("teamConfig")?["config"] else { return }
        if config.isNull { return app.message(Team.say("team-config-invalid"), problem: true) }
        let brief = order.split(whereSeparator: \.isNewline).filter { !String($0).isBlank }.prefix(6)
            .map { Team.safe($0.count > 180 ? $0.prefix(180) + "…" : String($0)) }
        let members = (config["members"].array ?? []).map {
            Kit.hint("\(Team.name($0)) · \(Team.client($0.text("client"))) · \(Team.model($0))")
        }
        let all = col(
            12, Kit.strong(Team.say("send-members")), members, Kit.strong(Team.say("send-brief")),
            Kit.hint(brief.joined(separator: "\n")), Kit.hint(Team.say("send-branch")), Kit.tone("warn", Team.say("send-cost")))
        guard await app.form(Team.say("send-title"), "", fields: Kit.scrollCode(all, 420), action: Team.say("send-confirm")),
            let latest = await app.call("teamConfig")?["config"]
        else { return }
        if repo != app.project?.repo || latest != config { return app.message(Team.say("send-changed"), problem: true) }
        if await app.ask("teamRunTodos", ["order": .string(order), "expectedConfig": config]) {
            app.turn(to: "team")
            app.pages.team.showRuns()
        }
    }
}
