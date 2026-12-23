// Coevon's own reading of the code behind the steps: risks, shared state, who calls whom, what a run passed through a
// function, and how functions stand up at the edges of what they accept. Nothing here asks a model unless the person says so.

import CoevonCore
import Foundation

@MainActor final class SignalsPanel {
    /// Only the selected steps' boundary tests, or everything there is to look for.
    static func show(boundary: Bool) { open(boundary: boundary, nil) }
    /// Opens with what is being looked for already filled in, and looks for it.
    static func find(_ words: String) { open(boundary: false, words) }
    private static func open(boundary: Bool, _ first: String?) {
        guard let map = app.data else { return }
        let p = SignalsPanel(map, boundary: boundary, first)
        app.present(p.panel)
        if boundary || first != nil { go { _ = await p.find(inSelection: boundary) } } else if map.signals != nil { p.render() }
    }

    private let map: MapData
    private let panel: Panel
    private let body = col(10)
    private let input: Area
    private let commits = Field(placeholder: tr("signals-week"))
    private let isOnlyBoundary: Bool
    private var isBySelection = false
    private var layer: SignalOverlay?
    /// The functions picked to be recorded, by id.
    private var watched: [Int: Bool] = [:]
    private var isBusy = false
    private var isClosed = false

    private init(_ map: MapData, boundary: Bool, _ first: String?) {
        (self.map, isOnlyBoundary, layer) = (map, boundary, map.signals)
        let count = app.sel.count
        panel = Panel(boundary ? "\(tr("boundary-title")) · \(count)" : tr("signals-title"), width: 680)
        panel.height = 720
        input = Area(first ?? "", placeholder: tr("signals-input"), least: 60, most: 160)
        if !boundary {
            input.view.call(tr("signals-input"))
            commits.text = layer?.report.commits.map(String.init) ?? ""
            commits.mostLetters = 3
            commits.chars = 10
            let find = Kit.slow(.primary, "magnifyingglass", tr("signals-find")) { [weak self] in
                await self?.find(inSelection: false) ?? false
            }
            let focus = Kit.slow(.ghost, "scope", "\(tr("signals-focus")) · \(count)") { [weak self] in
                await self?.find(inSelection: true) ?? false
            }
            let clear = Kit.ghost("xmark.circle", tr("signals-clear")) { [weak self] in
                guard let self, !isBusy else { return }
                self.map.signals = nil
                panel.close()
                if isCurrent { Self.redraw() }
            }
            panel.content.add(col(
                6, input, wrap(find, commits.grow(false).named(tr("signals-window")), focus.sensitive(count > 0), clear),
                Kit.hint(tr("signals-help"))))
        }
        panel.content.add(body)
        // It lives as long as its window does.
        panel.content.hold(self)
        panel.onClosed { [weak self] in self?.isClosed = true }
    }
    private static func redraw() {
        app.pages.graph.readActivity()
        app.refresh()
    }
    private var isCurrent: Bool { app.data === map }
    private func say(_ words: String) {
        body.clear()
        body.add(Kit.tone("warn", words).selectable())
    }

    private func find(inSelection: Bool) async -> Bool {
        if isBusy { return false }
        let words = inSelection ? "" : input.text
        if words.utf8.count > 256 * 1024 {
            say(tr("guide-trace-long"))
            return false
        }
        var args = ["--repo", map.repo, "signals"]
        if !commits.trimmed.isEmpty {
            guard let n = Int(commits.trimmed), (1...500).contains(n) else {
                say(tr("signals-window"))
                return false
            }
            args += ["--commits", String(n)]
        }
        if inSelection { args += app.sel.map { "--step=\($0)" } }
        isBusy = true
        input.view.isEditable = false
        body.clear()
        let spinner = Spinner()
        spinner.least = CGSize(width: 28, height: 28)
        body.add(spinner)
        let answer: Result<JSON, Error>
        do { answer = .success(try Self.read(try await Engine.run(map.path, args, input: words))) } catch { answer = .failure(error) }
        isBusy = false
        input.view.isEditable = true
        if isClosed { return false }
        switch answer {
        case .failure(let error):
            say(error.said)
            return false
        case .success(let v):
            let report = SignalReport(v)
            guard isCurrent, report.revision == map.doc.revision else {
                say(tr("guide-stale"))
                return false
            }
            input.text = ""
            watched = [:]
            isBySelection = inSelection
            layer = SignalOverlay(report)
            render()
            return true
        }
    }
    private static func read(_ answer: String) throws -> JSON {
        guard let v = JSON(parsing: answer) else { throw Problem(answer) }
        return v
    }
    /// Puts what was found on the map and shows it there.
    private func pin(_ layer: SignalOverlay, outcome: String? = nil) {
        panel.close()
        guard isCurrent else { return }
        map.signals = layer
        Self.redraw()
        if let outcome {
            app.select([outcome])
            app.reveal(outcome, on: "graph")
            return app.showDetails()
        }
        guard let first = layer.report.nodes.lazy.flatMap(\.steps).first else { return app.turn(to: "graph") }
        if app.sel.count <= 1 { app.select([first]) }
        app.reveal(first, on: "graph")
    }
    private func link(_ file: String, _ line: Int, _ words: String) -> Button {
        let b = Button().wear("flat", "quiet-link").align(.start).tipped("\(file) · \(line)")
        b.child = Kit.mono(words)
        b.whenClicked { [weak self] in
            guard let self, !isBusy else { return }
            panel.close()
            if isCurrent { app.openCode(at: file, line: line) }
        }
        return b
    }
    /// A part that is made when it is opened, while the panel is still there.
    private func part(_ words: String, _ build: @escaping (SignalsPanel) -> View) -> Expander {
        Kit.disclosure(words) { [weak self] in self.map(build) ?? col(0) }
    }

    // MARK: What was found

    private func render() {
        body.clear()
        guard let layer else { return }
        if isOnlyBoundary { return body.add(boundary(layer)) }
        let (r, h) = (layer.report, layer.report.history)
        let pin = Kit.primary("pin", "\(tr("signals-pin")) · \(layer.steps.count)") { [weak self] in
            if let self, !isBusy { self.pin(layer) }
        }
        let count = tr("signals-count", ["files": r.scanned, "nodes": r.nodes.count, "noise": r.trace.external])
        body.add(wrap(pin.sensitive(!layer.steps.isEmpty), Kit.hint(count)))
        body.add(Kit.hint(tr("signals-legend")))
        body.add(Kit.hint(h.available ? tr("signals-history", ["count": h.sampled, "bulk": h.skippedBulk]) : tr("signals-nogit")))
        if r.limited || h.limited { body.add(Kit.tone("warn", tr("signals-limited"))) }
        for at in r.trace.locations where at.state != "found" {
            let why = tr(at.state == "outOfRange" ? "guide-trace-range" : "guide-trace-unavailable")
            body.add(Kit.hint("\(at.file) · \(at.line)   \(why)"))
        }
        if !h.warnings.isEmpty {
            body.add(part("\(tr("signals-missing")) · \(h.warnings.count)") { own in
                col(2, h.warnings.map { w in
                    let share = 100 * w.together / max(1, w.total)
                    return own.link(w.missing, 1, "\(w.changed) → \(w.missing)   \(w.together)/\(w.total) (\(share)%)")
                })
            }.wear("tone-warn"))
        }
        if r.nodes.isEmpty { return body.add(Kit.hint(tr("signals-empty"))) }
        if let b = layer.boundary { body.add(Self.summary(b)) }
        if let run = layer.run {
            body.add(Kit.tone(run.success ? "success" : "warn", "\(tr(run.success ? "signals-success" : "signals-failed")) · \(run.samples.count)"))
            if run.limited { body.add(Kit.tone("warn", tr("signals-limited"))) }
            let missed = layer.missed.compactMap { layer.node($0)?.name }.sorted()
            if !missed.isEmpty { body.add(Kit.tone("warn", "\(tr("signals-missed")) · \(missed.joined(separator: ", "))")) }
        }
        if r.nodes.contains(where: \.testable) { body.add(part(tr("boundary-title")) { $0.boundary(layer) }) }
        if r.nodes.contains(where: \.watchable) { body.add(part(tr("signals-probe")) { $0.probe(layer) }) }
        let shared = Self.shared(layer)
        if !shared.isEmpty { body.add(part("\(tr("signals-state")) · \(shared.count)") { $0.states(shared) }) }
        more(layer, from: 0)
    }

    private typealias Shared = (key: String, places: [(node: SignalNode, event: SignalEvent)])
    /// Shared names and where each is written and read, the most used first and writing before reading.
    private static func shared(_ layer: SignalOverlay) -> [Shared] {
        var (all, at): ([Shared], [String: Int]) = ([], [:])
        for n in layer.report.nodes {
            for e in n.events where ["read", "write"].contains(e.kind) {
                if let i = at[e.key] {
                    all[i].places.append((n, e))
                } else {
                    at[e.key] = all.count
                    all.append((e.key, [(n, e)]))
                }
            }
        }
        return all.enumerated().sorted { ($1.element.places.count, $0.offset) < ($0.element.places.count, $1.offset) }.map { _, s in
            (s.key, s.places.filter { $0.event.kind == "write" } + s.places.filter { $0.event.kind != "write" })
        }
    }
    private func states(_ all: [Shared]) -> View {
        col(4, all.map { s in
            part("\(s.key) · \(s.places.count)") { own in
                let look = Kit.slow(.ghost, "magnifyingglass", "\(tr("signals-find")) · \(s.key)") { [weak own] in
                    guard let own, !own.isBusy else { return false }
                    own.input.text = s.key
                    return await own.find(inSelection: false)
                }
                return col(2, look.align(.start), s.places.map { n, e in
                    own.link(n.file, e.line, "\(signalKind(e.kind)) · \(n.name)   \(n.file) · \(e.line)")
                })
            }
        })
    }
    /// The next twelve functions.
    private func more(_ layer: SignalOverlay, from: Int) {
        let all = layer.report.nodes
        let to = min(from + 12, all.count)
        for n in all[from..<to] { body.add(node(layer, n)) }
        if to == all.count { return }
        let next = Kit.ghost("chevron.down", tr("guide-more", ["count": all.count - to]))
        next.whenClicked { [weak self, weak next] in
            guard let self, let next else { return }
            body.remove(next)
            more(layer, from: to)
        }
        body.add(next)
    }
    private func node(_ layer: SignalOverlay, _ n: SignalNode) -> View {
        var title = n.name
        if !n.steps.isEmpty { title += "  ·  \(n.steps.joined(separator: ", "))" }
        if !n.frames.isEmpty { title = "#\(n.frames.map(String.init).joined(separator: ", "))  \(title)" }
        let line = n.hits.first ?? n.line
        let one = col(
            3, Kit.tone(!n.frames.isEmpty ? "danger" : n.missing ? "warn" : "neutral", title), link(n.file, line, "\(n.file) · \(line)"))
        if layer.checks[n.id] != nil || layer.skipped.contains(n.id) { one.add(Self.details(layer, n)) }
        if n.recent > 0 || n.changed {
            one.add(Kit.tone(n.hot ? "success" : "neutral", "\(tr("signals-recent")) · \(n.recent)\(n.changed ? "  Δ" : "")"))
        }
        for v in layer.values[n.id] ?? [] { one.add(Kit.mono(v.display).selectable()) }
        for e in n.events {
            if e.risk { one.add(Kit.tone("warn", signalKind(e.kind))) }
            one.add(link(n.file, e.line, "\(e.risk ? "" : signalKind(e.kind)) \(e.key) · \(e.line)"))
        }
        for e in layer.report.edges where e.from == n.id {
            guard let to = layer.node(e.to) else { continue }
            let arrow = ["env": "┄", "call": "→", "frame": "→"][e.kind] ?? "┄→"
            one.add(link(to.file, e.target, "\(e.line) \(arrow) \(to.name) · \(signalKind(e.kind)) \(e.label)"))
        }
        return Kit.card(one)
    }

    // MARK: Recording a run

    private static func tick(_ words: String, _ on: Bool) -> Check {
        let c = Check()
        c.child = Kit.mono(words)
        c.isOn = on
        return c
    }
    private static func places(_ targets: [SignalNode]) -> JSON {
        JSON(targets.map { ["file": .string($0.file), "symbol": .string($0.symbol), "line": .int($0.line)] as JSON })
    }
    /// Runs the project's code in a copy. The window over it cannot be closed until the copy is gone again.
    private func execute(_ what: String, _ layer: SignalOverlay, _ request: JSON) async throws -> JSON {
        isBusy = true
        panel.canClose = false
        defer {
            panel.canClose = true
            isBusy = false
        }
        let args = ["--repo", map.repo, what, "--confirm", "--expected", layer.report.revision]
        return try Self.read(try await Engine.run(map.path, args, input: request.description))
    }
    private func probe(_ layer: SignalOverlay) -> View {
        let choices = layer.report.nodes.filter(\.watchable).map { n in
            let on = watched[n.id] ?? (layer.values[n.id] != nil)
            watched[n.id] = on
            let c = Self.tick("\(n.name) · \(n.file) · \(n.line)", on)
            c.whenToggled { [weak self, weak c] in if let c { self?.watched[n.id] = c.isOn } }
            return c
        }
        let (program, entry) = (Field(placeholder: "/usr/bin/python3"), Field(placeholder: "tests/reproduce.py"))
        let status = Kit.tone("warn", "").selectable()
        func picked(_ field: Field, _ label: String, _ kinds: [String]) -> View {
            let pick = Kit.iconButton("arrow.up.forward.square", "\(tr("changes-open-file")) · \(tr(label))") { [weak self] in
                go {
                    guard let file = await app.pickFile(tr("changes-open-file"), kinds: kinds), let self, !self.isBusy else { return }
                    // A program can be anywhere; what it runs is part of the project.
                    let inside = file.hasPrefix(self.map.repo + "/") ? String(file.dropFirst(self.map.repo.count + 1)) : nil
                    guard let path = kinds.isEmpty ? file : inside else { return status.text = tr("signals-entry") }
                    status.text = ""
                    field.text = path
                }
            }
            return row(4, Kit.field(tr(label), field).grow(), pick.align(nil, .end))
        }
        let run = Kit.slow(.primary, "play.fill", tr("signals-run")) { [weak self] in
            guard let self, !isBusy else { return false }
            let targets = layer.report.nodes.filter { self.watched[$0.id] == true }
            guard (1...16).contains(targets.count), !entry.trimmed.isEmpty, !program.trimmed.isEmpty else {
                status.text = tr("signals-required")
                return false
            }
            do {
                let run = ProbeRun(try await execute("signal-probe", layer, [
                    "program": .string(program.trimmed), "entry": .string(entry.trimmed), "targets": Self.places(targets),
                ]))
                guard run.cleaned, isCurrent else { throw Problem(tr("guide-stale")) }
                var next = layer
                next.attach(run, targets: targets.map(\.id))
                self.layer = next
                render()
                return true
            } catch {
                status.text = error.said
                return false
            }
        }
        return col(
            6, col(3, Kit.strong(tr("signals-watch")), choices), picked(program, "signals-program", []),
            picked(entry, "signals-entry", ["py", "js", "mjs", "cjs", "ts", "cts", "mts"]), Kit.tone("warn", tr("signals-consent")),
            run.align(.start), status)
    }

    // MARK: Boundary tests

    private func boundary(_ layer: SignalOverlay) -> View {
        func warn(_ words: String) -> Label { Kit.tone("warn", words) }
        if (layer.report.head ?? "").isEmpty { return warn(tr("boundary-git")) }
        let sel = app.sel
        let options = layer.report.nodes.filter { n in n.testable && (!isBySelection || n.steps.contains(where: sel.contains)) }
        if options.isEmpty { return warn(tr("boundary-unsupported")) }
        let left = isBySelection ? sel.filter { id in !options.contains { $0.steps.contains(id) } }.prefix(16) : []

        let picks = options.map { n in
            let was = layer.boundary != nil ? layer.checks[n.id] != nil : !n.hits.isEmpty
            let words = "\(n.steps.joined(separator: ", "))  \(n.name) · \(n.file) · \(n.line)".trimmed
            return (node: n, tick: Self.tick(words, options.count <= 16 && (isBySelection || was)))
        }
        let list = col(4, picks.map(\.tick))
        let compare = Check()
        compare.child = Kit.hint(tr("boundary-compare"))
        compare.isOn = true
        let chat = app.host.chat.flatMap { c in
            !c.model.trimmed.isEmpty && Choices.agents.contains(c.provider) ? c : nil
        }
        let agent = Check().sensitive(chat != nil)
        agent.child = Kit.hint(tr("boundary-agent") + (chat.map { " · \($0.providerName) \($0.model)" } ?? ""))
        agent.isOn = chat != nil

        // Programs the person pointed out, by the name the engine knows them by.
        var tools: [String: String] = [:]
        let runtime = Kit.disclosure(tr("boundary-runtime")) {
            let shown = Kit.hint("").selectable()
            let pick = Kit.slow(.ghost, "arrow.up.forward.square", tr("changes-open-file")) {
                guard let path = await app.pickFile(tr("boundary-runtime")) else { return true }
                guard let tool = Self.tool(fileName(path).lowercased()) else {
                    shown.text = tr("boundary-tools")
                    return false
                }
                tools[tool] = path
                shown.text = tools.values.sorted().joined(separator: "\n")
                return true
            }
            return col(4, Kit.hint(tr("boundary-tools")), pick.align(.start), shown)
        }
        let status = Kit.tone("warn", "").selectable()
        let run = Kit.slow(.primary, "play.fill", tr("boundary-run")) { [weak self] in
            guard let self, !isBusy else { return false }
            let targets = picks.filter(\.tick.isOn).map(\.node)
            guard (1...16).contains(targets.count) else {
                status.text = tr("boundary-count")
                return false
            }
            var request: JSON = [
                "head": JSON(layer.report.head), "compare": .bool(compare.isOn), "agent": nil, "targets": Self.places(targets),
            ]
            for t in ["python", "node", "clang", "rustc"] { request[t] = JSON(tools[t]) }
            if agent.isOn, let c = chat {
                request["agent"] = [
                    "provider": .string(c.provider), "model": .string(c.model), "effort": c.effort.isEmpty ? nil : .string(c.effort),
                ]
            }
            @MainActor func enable(_ on: Bool) {
                list.isSensitive = on
                compare.isSensitive = on
                agent.isSensitive = on && chat != nil
            }
            enable(false)
            defer { enable(true) }
            status.text = tr("boundary-running")
            do {
                let run = BoundaryRun(try await execute("signal-boundary", layer, request))
                guard run.cleaned, run.head == layer.report.head, isCurrent else { throw Problem(tr("guide-stale")) }
                var next = layer
                next.attach(run, targets: targets.map(\.id))
                if let step = next.boundaryFocus ?? targets.lazy.flatMap(\.steps).first {
                    // The result belongs beside the step it is about.
                    pin(next, outcome: step)
                } else {
                    self.layer = next
                    render()
                }
                return true
            } catch {
                status.text = error.said
                return false
            }
        }
        return col(
            8, Kit.hint(tr("boundary-help")), options.allSatisfy(\.watchable) ? nil : Kit.hint(tr("boundary-native")),
            left.isEmpty ? nil : warn("\(tr("boundary-skipped")) · \(left.joined(separator: ", "))"),
            layer.report.limited ? warn(tr("signals-limited")) : nil, list, compare, agent,
            Kit.hint(tr(chat != nil ? "boundary-provider" : "boundary-local")), runtime, warn(tr("boundary-consent")), run.align(.start),
            status)
    }
    /// `python3.13` and `clang-18` are those programs too.
    private static func tool(_ file: String) -> String? {
        var name = Substring(file)
        while let c = name.last, c.isASCII, c.isNumber || c == "." || c == "-" { name.removeLast() }
        return name == "clang++" ? "clang" : ["python", "node", "clang", "rustc"].first { $0 == name }
    }

    static func summary(_ run: BoundaryRun) -> View {
        let isWhole = run.passed == run.cases.count && run.skipped.isEmpty
        return col(
            4, Kit.tone(run.failed > 0 ? "danger" : isWhole ? "success" : "warn", run.summary),
            Kit.hint("\(run.source) · \(tr("boundary-cleaned"))"),
            run.guardFailed > 0 ? Kit.hint(tr("boundary-guard-count", ["count": run.guardFailed])) : nil)
    }
    private static func one(_ c: BoundaryCase) -> View {
        let category = c.category == "agent" ? "extra" : c.category
        let issue = c.issue.flatMap { $0.isEmpty || $0 == category ? nil : " · " + tr("boundary-\($0)") } ?? ""
        return col(
            3, Kit.tone(c.tone, "\(tr("boundary-\(c.status)")) · \(tr("boundary-\(category)"))\(issue)"),
            Kit.mono(c.details).selectable(), Kit.hint(c.basisText))
    }
    /// How one function stood up: the first case that needs a look, and the rest behind it.
    static func details(_ layer: SignalOverlay, _ n: SignalNode) -> View {
        if layer.skipped.contains(n.id) { return Kit.tone("warn", tr("boundary-unsupported")) }
        var rest = layer.checks[n.id] ?? []
        let first = (rest.firstIndex(where: \.hasFailed) ?? rest.firstIndex { ["blocked", "review"].contains($0.status) })
            .map { rest.remove(at: $0) }
        return col(6, first.map(one), rest.isEmpty ? nil : Kit.disclosure("\(tr("boundary-cases")) · \(rest.count)") { col(10, rest.map(one)) })
    }
}
