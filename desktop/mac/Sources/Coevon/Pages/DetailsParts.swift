// What each part of an item's details holds.

import CoevonCore

extension DetailsPane {
    // MARK: What it is

    static func head(_ d: MapData, _ id: String, _ owners: [String]) -> View {
        let top: View, what: String
        if let n = d.step(id) {
            let s = d.stage(of: id) ?? Stage()
            let bits = [data("\(s.id) \(s.name)"), data(d.laneName(d.lane(s.lane)))] + (n.group.isEmpty ? [] : [data(n.group)])
            (top, what) = (header(id, "lane-\(d.slot(s.lane) % 6)", n.title, bits.joined(separator: " · ")), n.what)
        } else if let m = d.module(id) {
            let from = m.source.isEmpty ? "" : tr("details-from", ["source": m.source])
            let sub = tr("details-interface-module", ["group": kindLabel(m.group), "kind": kindLabel(m.kind)]) + from
            (top, what) = (header(Layout.shortName(m), "interface", m.name, sub), m.what)
        } else {
            return col(0)
        }
        return col(
            12, top, owners.isEmpty ? nil : wrap(owners.map { Kit.role($0, tr("todo-role-tip")) }),
            what.isEmpty ? nil : Kit.text(what).selectable(), d.signals.flatMap { found(id, $0) })
    }

    /// What was read from the code of this step, the troubles first.
    private static func found(_ id: String, _ layer: SignalOverlay) -> View? {
        func isChecked(_ n: SignalNode) -> Bool { layer.checks[n.id] != nil || layer.skipped.contains(n.id) }
        /// More of the first number, then of the next.
        func weight(_ n: SignalNode) -> [Int] {
            [
                layer.checks[n.id]?.contains(where: \.hasFailed) == true ? 1 : 0, isChecked(n) ? 1 : 0,
                layer.values[n.id] != nil ? 1 : 0, n.frames.count, n.events.count,
            ]
        }
        let sites = layer.nodes(of: id).enumerated()
            .sorted { a, b in
                let (x, y) = (weight(a.element), weight(b.element))
                return x == y ? a.offset < b.offset : y.lexicographicallyPrecedes(x)
            }.map(\.element)
        if sites.isEmpty { return nil }
        let summary = layer.boundary.flatMap { run in sites.contains(where: isChecked) ? SignalsPanel.summary(run) : nil }
        return col(
            4, Kit.strong(tr("signals-title")), summary,
            sites.prefix(layer.boundary == nil ? 6 : 16).map { n in found(at: n, layer, isChecked: isChecked(n)) })
    }
    private static func found(at n: SignalNode, _ layer: SignalOverlay, isChecked: Bool) -> [View] {
        let at = n.hits.first ?? n.line
        var out: [View] = [Kit.link("\(n.name) · \(at)") { app.openCode(at: n.file, line: at) }.tipped(n.file)]
        if isChecked { out.append(SignalsPanel.details(layer, n)) }
        if n.missing { out.append(Kit.tone("warn", tr("signals-missing"))) }
        out += (layer.values[n.id] ?? []).prefix(4).map { Kit.mono($0.display) }
        var groups: [(event: SignalEvent, lines: [Int])] = []
        for e in n.events {
            if let i = groups.firstIndex(where: { $0.event.kind == e.kind && $0.event.key == e.key }) {
                groups[i].lines.append(e.line)
            } else {
                groups.append((e, [e.line]))
            }
        }
        out += groups.prefix(6).map { e, all in
            let label = "\(signalKind(e.kind)) · \(e.key)"
            guard ["read", "write"].contains(e.kind) else { return Kit.tone(e.risk ? "warn" : "", label) }
            let lines = Set(all).sorted()
            return Kit.link(label + (lines.count > 1 ? "  ×\(lines.count)" : "")) { SignalsPanel.find(e.key) }
                .tipped("\(n.file) · \(lines.prefix(16).map(String.init).joined(separator: ", "))")
        }
        out += layer.report.edges.filter { $0.from == n.id }.prefix(4).compactMap { e in
            layer.node(e.to).map { to in
                Kit.link("→ \(to.name) · \(signalKind(e.kind))") {
                    guard to.steps.count == 1 else { return app.openCode(at: to.file, line: e.target) }
                    app.select(to.steps)
                    app.reveal(to.steps[0], on: "graph")
                }.tipped(e.label)
            }
        }
        return out
    }

    // MARK: The parts

    func tags(_ d: MapData, _ id: String, _ run: Activity.StepRun?) -> [Tag] {
        var out: [Tag] = []
        let asks = Activity.proposals(d, all: true).filter { $0.event.touches(id) }.count + (run?.questions.count ?? 0)
        if asks > 0 {
            out.append(Tag(
                "asks", "questionmark.circle", tr("details-waiting-for-you"), "", count: ("warn", tr("details-text-2", ["asks": asks])),
                problem: true
            ) { [weak self] in self?.live(.asks, gap: 20) ?? col(0) })
        }
        out.append(codeTag(d, id))
        if let n = d.step(id) { out += stepTags(d, n, run ?? Activity.StepRun()) }
        if let m = d.module(id) { out += moduleTags(d, m) }
        if d.isStep(id), Assembly.showsTakeAlong {
            let key = "\(Self.place(d, id))|\(d.serial)"
            let known = takes[key]
            out.append(Tag(
                "take", "folder", tr("details-taking-brings"), version(key, known != nil),
                count: ("neutral", known.map { tr("details-files", ["files": $0.files, "lines": $0.lines]) } ?? tr("details-open-see"))
            ) { [weak self] in self?.takeAlong(d, id, key) ?? col(0) })
        }
        let reaches = d.reach([id], up: false).count + d.reach([id], up: true).count
        out.append(Tag(
            "reach", "eye", tr("details-reach"), Self.reachVersion(d, [id]),
            count: ("neutral", reaches == 0 ? tr("details-reaches-nothing-else") : tr("details-reach-2", ["reach": reaches]))
        ) { Self.reach(d, [id]) })
        return out
    }
    private func codeTag(_ d: MapData, _ id: String) -> Tag {
        let code = d.code(of: id)
        let hasProblem = d.problems.contains { p in ["：", ": ", " ·"].contains { p.hasPrefix(id + $0) } }
        let anchors = d.doc.resolved.anchors.filter {
            $0.ownerId == id && $0.status != "verified" && (hasProblem || !$0.flags.contains("legacy"))
        }
        let count = !anchors.isEmpty
            ? tr("details-count", ["count": anchors.count])
            : code.isEmpty ? tr("details-no-code-marked") : tr("todo-places", ["count": code.count])
        return Tag(
            "code", "doc.text", tr("details-code-2"), version(d.serial), count: (anchors.isEmpty ? "neutral" : "warn", count)
        ) {
            col(
                8,
                anchors.map { x in
                    col(4, Kit.pill("warn", Runs.anchorStatus(x.status)).align(.start), Kit.hint(x.reason).selectable())
                }, code.isEmpty ? Kit.hint(tr("details-no-code-location-recorded")) : Self.codeList(d, code))
        }
    }
    private func moduleTags(_ d: MapData, _ m: Module) -> [Tag] {
        let users = d.users(of: m.id).count
        var out = [Tag(
            "users", "square.stack.3d.up", tr("details-used-by"), version(d.serial),
            count: ("neutral", users == 0 ? tr("details-no-steps") : tr("todo-steps", ["count": users]))
        ) { Self.users(d, m) }]
        let facts = m.config.count + m.pins.count + m.irq.count + m.dma.count
        if facts > 0 {
            out.append(Tag(
                "facts", "info.circle", tr("details-settings"), version(d.serial),
                count: ("neutral", tr("details-facts", ["facts": facts]))
            ) { Self.facts(m) })
        }
        let rows = Activity.evidence(d, module: m.id).count
        out.append(Tag(
            "evidence", "paperclip", tr("details-run-evidence"), "",
            count: ("neutral", rows == 0 ? tr("details-none-2") : tr("details-evidence", ["evidence": rows]))
        ) { [weak self] in
            col(12, Kit.hint(tr("details-saved-with-time-was")), self?.live(.evidence), Runs.attachEvidence(m.id))
        })
        return out
    }
    private func stepTags(_ d: MapData, _ n: Step, _ run: Activity.StepRun) -> [Tag] {
        var out: [Tag] = []
        let links = d.links(of: n.id)
        if !links.isEmpty {
            out.append(Tag(
                "links", "point.3.filled.connected.trianglepath.dotted", tr("nav-modules"), version(d.serial),
                count: ("neutral", tr("details-text-3", ["count": links.count]))
            ) {
                let all = links.keys.enumerated().map { (at: $0.offset, module: $0.element, link: links[$0.element] ?? LinkInfo()) }
                    .sorted { (howRank($0.link.how), $0.at) < (howRank($1.link.how), $1.at) }
                return Self.chips(all.map { _, m, l in
                    (m, "\(d.title(m)) · \(howShown(l.how))",
                     l.auto ? tr("details-found-automatically", ["at": l.at]) : tr("details-written-in-map"))
                })
            })
        }
        let facts = [n.timing, n.state, n.records].filter { !$0.isEmpty }.count + (n.settings.isEmpty ? 0 : 1)
        if facts > 0 {
            out.append(Tag(
                "facts", "info.circle", tr("details-conditions"), version(d.serial),
                count: ("neutral", tr("details-facts", ["facts": facts]))
            ) { Self.facts(n) })
        }
        out.append(workTag(d, n, run))

        let written = Activity.criteria.filter { n.criteria[$0.key]?.trimmed.isEmpty == false }.count
        let all = Activity.criteria.count
        let count = written == 0
            ? tr("details-not-written-yet")
            : written == all ? tr("details-total", ["total": all]) : tr("details-written", ["written": written, "total": all])
        out.append(Tag(
            "criteria", "checklist", tr("details-acceptance-criteria"), version(n.criteria), count: ("neutral", count)
        ) { [weak self] in self?.criteria(d, n) ?? col(0) })

        let tone = ["green": "success", "red": "danger", "stale": "warn"][run.test ?? ""] ?? "neutral"
        let tests = run.test.map(Activity.testLabel)
            ?? (n.tests.isEmpty ? tr("tests-none") : tr("details-text-3", ["count": n.tests.count]))
        out.append(Tag(
            "tests", "checkmark.seal", tr("compare-tests"), version(n.tests), count: (tone, tests),
            problem: ["red", "stale"].contains(run.test)
        ) { [weak self] in self?.tests(d, n) ?? col(0) })
        if let past = historyTag(d, n.id) { out.append(past) }
        return out
    }
    private func workTag(_ d: MapData, _ n: Step, _ run: Activity.StepRun) -> Tag {
        let tasks = (app.host.tasks?.steps[n.id] ?? []).map { (task: $0, name: taskName($0.task)) }
        let isTrouble = ["failed", "undetermined", "returned"].contains(run.kind)
        let count = run.kind.map(Activity.label)
            ?? (tasks.isEmpty ? tr("details-none-2") : tr("details-working", ["working": tasks.count]))
        let seen = version(d.serial, tasks, run.kind, run.failed, run.claims, run.progress, run.test, run.checks)
        return Tag(
            "work", "gearshape", tr("details-agent-work"), seen,
            count: (isTrouble ? "danger" : run.kind != nil ? "accent" : "neutral", count), problem: isTrouble
        ) {
            let rows = tasks.map { t, name in
                Kit.split(wrap(Kit.pill(t.tone, t.state), Kit.hint(name)), Kit.ghost("", tr("details-view-task")) { app.openTask(t.task) })
            }
            return col(12, rows.isEmpty ? nil : col(4, rows), Self.status(n, run))
        }
    }
    private func historyTag(_ d: MapData, _ id: String) -> Tag? {
        let changes = d.doc.history.filter { $0.kind != "decision" && $0.ids.contains(id) }
        let decisions = Activity.decisions(d, step: id)
        let wanted = (app.host.requirements?.items ?? []).filter { $0.steps.contains(id) }
        let total = changes.count + decisions.count + wanted.count
        if total == 0 { return nil }
        let names = wanted.flatMap(\.tasks).map { taskName($0.task) }
        return Tag(
            "history", "clock.arrow.circlepath", tr("details-history"), version(changes, decisions, wanted, names),
            count: ("neutral", tr("details-count-2", ["count": total]))
        ) {
            let past = changes.reversed().prefix(8).map { col(4, Kit.hint("\($0.at) \($0.by)"), Kit.text($0.note).selectable()) }
            return col(20, Self.requirements(wanted), past.isEmpty ? nil : col(12, past), Self.pastDecisions(id, decisions))
        }
    }

    /// The questions and proposals that wait for the person here.
    static func asks(_ d: MapData, _ id: String, _ run: Activity.StepRun) -> [Item] {
        func heading(_ key: String, _ words: String, _ count: Int) -> [Item] {
            count == 0 ? [] : [Item(key, version(count)) { Kit.strong(tr(words, ["count": count])) }]
        }
        let proposals = Activity.proposals(d, all: true).filter { $0.event.touches(id) }
        return heading("questions", "details-open-questions", run.questions.count)
            + run.questions.map { q in Item("question \(q.event.id)", version()) { Runs.question(q.event, q.task) } }
            + heading("proposals", "details-related-map-proposals-waiting", proposals.count)
            + proposals.map { p in Item("proposal \(p.event.id)", version()) { Runs.proposal(p.event, p.task) } }
    }

    static func codeList(_ d: MapData, _ anchors: [String]) -> View {
        let rows = anchors.prefix(16).map { anchor in
            let (file, name) = splitAnchor(anchor)
            let full = d.diskPath(file)
            let open = Button().wear("flat", "row-button").named(tr("details-open-code", ["a": anchor]))
            open.child = col(0, Kit.mono(name.isEmpty ? fileName(file) : name).oneLine(), Kit.hint(file).oneLine())
            open.whenClicked { app.openCode(anchor) }
            let copy = Kit.iconButton("doc.on.doc", tr("details-copy-code-location", ["a": anchor])) {
                app.copy(name.isEmpty ? full : "\(full)  \(name)", tr("details-code-location-copied"))
            }
            let r = Kit.split(
                open.tipped(tr("details-open", ["fullPath": full])), copy.tipped(tr("details-copy-code-location-2")))
            r.gap = 4
            return r
        }
        return col(2, rows, anchors.count > 16 ? Kit.hint(tr("details-anchors", ["anchors": anchors.count - 16])) : nil)
    }

    // MARK: Facts

    @MainActor private struct Facts {
        let grid = Grid(12, 8)
        private var count = 0
        mutating func put(_ label: String, _ value: View?) {
            guard let value else { return }
            let l = Kit.hint(label).align(nil, .start).most(chars: 10)
            l.least.width = 52
            grid.attach(l, 0, count)
            grid.attach(value.grow(), 1, count)
            count += 1
        }
        mutating func put(_ label: String, words: String) { put(label, words.isEmpty ? nil : Kit.text(words).selectable()) }
        mutating func put(_ label: String, pills: [String]) { put(label, pills.isEmpty ? nil : wrap(pills.map { Kit.pill("", $0) })) }
    }
    private static func facts(_ n: Step) -> View {
        var f = Facts()
        f.put(tr("details-timing"), words: n.timing)
        f.put(tr("details-state"), words: n.state)
        f.put(tr("details-settings-2"), pills: n.settings)
        f.put(tr("details-records"), words: n.records)
        return f.grid
    }
    private static func facts(_ m: Module) -> View {
        func word(_ v: Ordered<JSON>, _ key: String) -> String { v[key]?.word ?? "" }
        var f = Facts()
        if !m.config.isEmpty {
            f.put(tr("details-settings"), col(4, m.config.keys.prefix(24).map { Kit.text("\($0) = \(word(m.config, $0))").selectable() }))
        }
        f.put(tr("details-pins"), pills: m.pins.map { "\(word($0, "pin")) \(word($0, "signal"))" })
        let irq = m.irq.map { tr("details-priority", ["get": word($0, "name"), "get2": word($0, "priority")]) }
        f.put(tr("details-interrupts"), words: irq.joined(separator: "\n"))
        f.put("DMA", words: m.dma.map { $0.values.map(\.word).joined(separator: " · ") }.joined(separator: "\n"))
        return f.grid
    }
    private static func users(_ d: MapData, _ m: Module) -> View {
        var f = Facts()
        let users = d.users(of: m.id).enumerated().sorted { (d.rank(of: $0.element.step), $0.offset) < (d.rank(of: $1.element.step), $1.offset) }
        f.put(
            tr("library-kind-step"),
            users.isEmpty
                ? Kit.hint(tr("details-no-step-uses-yet"))
                : chips(users.map { ($0.element.step, "\($0.element.step) · \(howShown($0.element.link.how))", d.title($0.element.step)) }))
        if !m.via.isEmpty { f.put(tr("details-via"), chips(m.via.map { ($0, d.title($0), nil) })) }
        let devices = d.modules.filter { $0.via.contains(m.id) }
        if !devices.isEmpty { f.put(tr("details-attached"), chips(devices.map { ($0.id, $0.name, nil) })) }
        return f.grid
    }

    // MARK: What it would take along

    private func takeAlong(_ d: MapData, _ id: String, _ key: String) -> View {
        if let t = takes[key] { return Self.taken(d, t) }
        let said = Kit.hint(tr("details-working-out"))
        go { [weak self] in
            guard let t = await Assembly.takeAlong(nil, id) else { return said.text = tr("details-can-t-be-worked") }
            guard t.state == "ready" else { return said.text = t.problem ?? tr("details-can-be-worked-out") }
            self?.takes[key] = t
            app.refresh()
        }
        return said
    }
    private static func taken(_ d: MapData, _ t: TakePreviewState) -> View {
        let said = tr("details-files-2", ["files": t.files, "lines": t.lines, "t": t.functions.count])
            + (t.outside > 0 ? tr("details-uses-outside", ["outside": t.outside]) : "")
            + tr(t.needs.isEmpty ? "details-depends-on-no-other" : "details-also-needs-these-steps")
        return col(6, Kit.hint(said), t.needs.isEmpty ? nil : chips(t.needs.map { ($0, "\($0) \(d.title($0))", nil) }))
    }

    // MARK: How far it reaches

    static func reachVersion(_ d: MapData, _ ids: [String]) -> String { version(d.serial, ids, app.picked.trace, app.picked.traced.count) }
    static func reach(_ d: MapData, _ ids: [String]) -> View {
        let (now, traced) = (app.picked.trace, app.picked.traced)
        func side(_ icon: String, _ label: String, _ way: String, _ tip: String) -> View {
            let (n, label) = (d.reach(ids, up: way == "up").count, tr(label))
            let b = Toggle().sensitive(n > 0 || now == way)
            b.child = row(8, Kit.icon(icon), Kit.text(tr("details-text-5", ["text": label, "n": n])))
            b.isOn = now == way
            b.whenClicked { app.set(trace: way) }
            return b.named(tr("details-trace-n", ["text": label, "n": n])).tipped(tr(tip))
        }
        let levels = now.isEmpty ? [:] : Dictionary(grouping: traced.keys) { traced[$0]! }
        return col(
            8, Kit.hint(tr("details-trace-along-data-control")),
            wrap(
                side("arrow.down", "details-downstream", "down", "details-what-changing-would-reach"),
                side("arrow.up", "details-upstream", "up", "details-what-depends-on-u")),
            levels.keys.sorted().prefix(6).map { level in
                let all = levels[level]!.sorted { (d.rank(of: $0), $0) < (d.rank(of: $1), $1) }
                return Kit.hint(tr("details-level", [
                    "key": level, "join": joined(all.prefix(12)), "ids": all.count > 12 ? tr("details-in-all", ["count": all.count]) : "",
                ]))
            })
    }

    // MARK: What was asked for and decided

    private static func requirements(_ rows: [RequirementView]) -> View? {
        if rows.isEmpty { return nil }
        let cards = rows.map { r in
            let status = r.status.map { s in
                wrap(
                    Kit.statusPill(s.tone, s.text),
                    s.total > 0 ? s.passed.map { Kit.hint(tr("details-item-by-item-review", ["passed": $0, "total": s.total])) } : nil)
            }
            let conditions = r.acceptance.prefix(5).enumerated().map { "\($0.offset + 1). \($0.element)" }.joined(separator: "\n")
                + (r.acceptance.count > 5 ? tr("details-n-r", ["r": r.acceptance.count - 5]) : "")
            let tasks = r.tasks.map { t in
                let titled = taskName(t.task)
                let name = titled == t.task
                    ? tr("details-task-dispatched-from-version", ["version": t.version])
                    : tr("details-version-2", ["version": t.version, "titled": data(titled)])
                let open = Kit.ghost("", tr("details-view-task")) { app.openTask(t.task) }
                return Kit.split(
                    wrap(Kit.pill(t.tone, t.state), Kit.hint(name)),
                    open.named(tr("details-view-task-2", ["name": name, "state": t.state])))
            }
            return col(
                8, wrap(Kit.strong(r.goal).selectable(), Kit.hint(tr("details-version", ["version": r.version]))), status,
                r.acceptance.isEmpty ? nil : col(4, Kit.hint(tr("details-acceptance-conditions")), Kit.hint(conditions).selectable()),
                tasks.isEmpty ? Kit.hint(tr("details-not-dispatched-yet")) : nil, tasks)
        }
        return col(16, Kit.strong(tr("details-requirements", ["count": rows.count])), cards)
    }
    private static func pastDecisions(_ id: String, _ all: [Activity.Decision]) -> View? {
        if all.isEmpty { return nil }
        let rows = all.map { h in
            var bits = [
                h.agent == "human" ? tr("details-your-note")
                    : h.agent.isEmpty ? tr("details-question") : tr("details-asked", ["provider": Kit.provider(h.agent)]),
                Runs.when(h.at),
            ].filter { !$0.isEmpty }
            if let task = h.task, !task.isEmpty {
                let named = taskName(task)
                bits.append(named == task ? tr("details-asked-in-task-2") : tr("details-asked-in-task", ["named": named]))
            }
            let others = h.ids.filter { $0 != id }
            if !others.isEmpty { bits.append(tr("details-also-on", ["join": joined(others)])) }
            return col(
                4, Kit.text(tr("details-q") + h.question).selectable(),
                h.options.isEmpty ? nil : Kit.hint(tr("details-options") + h.options.joined(separator: " / ")),
                Kit.strong(tr("details-text-4") + h.answer).selectable(), Kit.hint(bits.joined(separator: " · ")))
        }
        return col(12, Kit.strong(tr("details-past-decisions", ["count": all.count])), rows)
    }
}
