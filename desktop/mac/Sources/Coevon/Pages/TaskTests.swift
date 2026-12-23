// The required tests of a phase: how each went, and the command the person runs it with.

import CoevonCore

@MainActor enum TaskTests {
    /// The phase whose results were asked for, one whose reading was refused, and one whose reading the service took on. Its
    /// changes arrive before its answer, so once the answer is in, the reading shows as running until it ends.
    struct Asked {
        var of: String?
        var hasFailed = false
        var isSent = false
    }
    private static func read(_ t: TaskState, _ stage: String, _ asked: String, on page: TasksPage, redraws: Bool) async -> Bool {
        page.tests = Asked(of: asked)
        if redraws { page.redraw(t) }
        let ok = await TasksPage.run(t, ["action": "tests", "stage": .string(stage)])
        // An answer for a phase that is no longer the one asked about changes nothing.
        if page.tests.of == asked {
            (page.tests.hasFailed, page.tests.isSent) = (!ok, ok)
            page.redraw(t)
        }
        return ok
    }

    static func make(_ t: TaskState, _ s: StageView, on page: TasksPage) -> View {
        if s.requiredTests.isEmpty { return Kit.hint(tr("tasks-no-required-tests-were")) }
        if t.running != nil { return Kit.hint(tr("tasks-tests-can-be-seen")) }
        guard let tests = t.tests[s.id] else { return reading(t, s, on: page) }
        return col(12, tests.map { one(t, s, $0) })
    }
    /// What is saved is read once when this opens. A reading that did not get through can be tried again.
    private static func reading(_ t: TaskState, _ s: StageView, on page: TasksPage) -> View {
        let asked = "\(TasksPage.subject(t))|\(s.id)"
        let isNew = page.tests.of != asked
        if isNew {
            // Asked once this row has been put together, since asking draws it again.
            later { [weak page] in
                guard let page, page.tests.of != asked else { return }
                go { _ = await read(t, s.id, asked, on: page, redraws: false) }
            }
        }
        let names = s.requiredTests.map { Kit.mono($0) }
        if isNew || !page.tests.hasFailed && !page.tests.isSent { return col(12, Kit.hint(tr("tasks-reading-test-results")), names) }
        let again = Kit.slow(.secondary, "arrow.clockwise", tr("menu-reload")) { [weak page] in
            guard let page else { return false }
            return await read(t, s.id, asked, on: page, redraws: true)
        }
        return col(12, Kit.hint(tr("tasks-couldn-t-read-test")), again.align(.start), names)
    }

    private static func one(_ t: TaskState, _ s: StageView, _ x: TestView) -> View {
        // The state says how it went. An exit code is shown only when it failed.
        let code = x.exitCode.flatMap { $0 == 0 ? nil : Kit.hint(tr("tasks-exit-code", ["code": $0])) }
        let all = col(
            8, wrap(Kit.strong(x.name), Kit.pill(x.tone, x.status), code), x.detail.isEmpty ? nil : Kit.hint(x.detail).selectable(),
            x.report.map { Kit.hint(tr("tasks-report", ["getFileName": fileName($0)])).tipped($0) })
        // The map check is the program's own: it runs by itself at acceptance and has no command to edit.
        if x.builtIn {
            all.add(Kit.hint(tr("tasks-archmap-s-own-map")))
            return all
        }
        if x.commandHidden {
            all.add(Kit.hint(tr("tasks-saved-command-contains-credentials")))
            // What the service keeps hidden is not kept in the window's own file either.
            remember(x.name, nil)
        }
        all.add(form(t, s, x))
        return all
    }
    private static func remember(_ name: String, _ saved: SavedTest?) {
        if saved == nil, app.state.tests[name] == nil { return }
        app.state.tests[name] = saved
        app.saveLater()
    }
    private static func known(_ x: TestView) -> Command {
        if x.commandHidden { return Command() }
        return x.command.flatMap(Command.init(reading:))
            ?? app.state.tests[x.name].map { Command($0.program, $0.args, timeout: $0.timeout) }
            ?? Command.suggested(x.name, repo: app.data?.repo ?? "")
    }
    private static func form(_ t: TaskState, _ s: StageView, _ x: TestView) -> View {
        let now = known(x)
        let program = Field(Command.name(of: now.program), placeholder: tr("tasks-for-example-python"))
        let args = Field(now.argsLine, placeholder: tr("tasks-for-example-m-pytest"))
        let time = NumberField(1, 86400, by: 30)
        time.value = now.timeout
        (program.chars, args.chars) = (14, 28)
        let fields = wrap(
            Kit.field(tr("tasks-program"), program), Kit.field(tr("tasks-arguments"), args),
            Kit.field(tr("tasks-time-limit-in-seconds"), time))
        // Each field says which test it belongs to.
        for (v, words) in [
            (program, "tasks-program-2"), (args, "tasks-arguments-2"), (time, "tasks-time-limit-in-seconds-2"),
        ] as [(View, String)] { v.call(tr(words, ["name": x.name])) }
        if now.program.hasPrefix("/") { program.tip = now.program }
        let test: (String) -> JSON = { ["action": .string($0), "stage": .string(s.id), "name": .string(x.name)] }
        let save = Kit.slow(.secondary, "play.fill", tr("tasks-save-run")) { [weak program, weak args, weak time] in
            guard let program, let args, let time else { return false }
            let command: Command
            do { command = try read(now, program.text, args.text, time.value) } catch {
                app.message(error.said, problem: true)
                return false
            }
            // Saved and run as one: a run asked for separately would meet the save still in progress.
            var what = test("configureTest")
            what["command"] = command.json
            what["run"] = true
            guard await TasksPage.run(t, what) else { return false }
            // Kept for the next task unless it carries something that must not be written down.
            remember(x.name, command.secret ? nil : SavedTest(program: command.program, args: command.args, timeout: command.timeout))
            return true
        }
        let again = Kit.slow(.secondary, "arrow.clockwise", tr("tasks-run-again")) { await TasksPage.run(t, test("runTest")) }
        return col(8, fields, wrap(save, x.hasCommand ? again : nil))
    }
    private static func read(_ now: Command, _ program: String, _ args: String, _ timeout: Int) throws -> Command {
        let name = program.trimmed.trimmingCharacters(in: ["\""]).trimmed
        if name.isEmpty { throw Problem(tr("tasks-enter-program-s-name")) }
        // A program left as it was keeps the file it was found at, while that file is still there.
        var found = now.program
        if name != Command.name(of: now.program) || !now.program.hasPrefix("/") || !isFile(now.program) {
            switch Command.find(name, repo: app.data?.repo ?? "") {
            case .success(let path): found = path
            case .failure(let missing): throw Problem(missing.words)
            }
        }
        guard let all = Command.split(args) else { throw Problem(tr("tasks-arguments-have-unmatched-quote")) }
        if all.count > 512 || all.contains(where: { $0.utf8.count > 32767 || $0.contains("\0") }) {
            throw Problem(tr("tasks-at-most-512-arguments"))
        }
        return Command(found, all, timeout: min(max(timeout, 1), 86400))
    }
}
