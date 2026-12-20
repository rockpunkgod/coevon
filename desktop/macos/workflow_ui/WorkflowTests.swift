import AppKit
import XCTest

// A separate XCTest runner. The only interactions with the app are its normal
// launch arguments, accessibility elements and keyboard; no host RPC or in-app
// test hook can substitute for a displayed and confirmed native control.
private struct Fixture: Decodable {
    let app: String
    let root: String
    let oracleNonce: String
    let project: String
    let map: String
    let tasks: String
    let cases: [String: String]
    let environment: [String: String]
    let savedStageReports: [String: String]

    func id(_ name: String) throws -> String { try XCTUnwrap(cases[name]) }
}

private enum OraclePhase: String {
    case lifecycleBefore = "lifecycle-before"
    case orphanRecovered = "orphan-recovered"
    case orphanRetried = "orphan-retried"
    case returnedRetried = "returned-retried"
    case historyRead = "history-read"
    case unchanged, reviewed, preview, merged
    case revertPreview = "revert-preview"
    case revertCancelled = "revert-cancelled"
    case reverted
}

@MainActor
private final class WindowDriver {
    let app: XCUIApplication
    let fixture: Fixture
    private var nextOracleCheck = 1
    init(_ fixture: Fixture) {
        self.fixture = fixture
        self.app = XCUIApplication(url: URL(fileURLWithPath: fixture.app))
    }

    // AppKit can omit an AX identifier from a native container or expose its
    // title/value instead. Query by actual role, and only fall back to an exact
    // visible name (or the only table/detail/form field in the scoped window).
    // Never pick the first result from an ambiguous mutation control.
    private static let buttons: [String: String] = [
        "worktree.tests": "Read saved tests…",
        "saved-tests.confirm": "Read saved results",
        "worktree.start": "Start next stage…",
        "worktree.recover": "Recover interrupted run…",
        "worktree.retry": "Start new round…",
        "recover.apply": "Mark interrupted",
        "retry.apply": "Create new round",
        "recover.cancel": "Cancel",
        "retry.cancel": "Cancel",
        "worktree.prepare-revert": "Prepare revert…",
        "worktree.review-revert": "Review revert…",
        "revert.cancel": "Cancel preview",
        "revert.apply": "Apply revert",
        "worktree.diff": "Load changes",
        "worktree.history": "Task history…",
        "history.latest": "Latest", "history.newer": "Newer",
        "history.older": "Older", "history.earliest": "Earliest",
        "history.read-stage": "Read delivery changes", "history.close": "Close",
        "worktree.manual": "Review stage…",
        "worktree.accept": "Review acceptance…",
        "worktree.preview": "Prepare merge preview…",
        "worktree.integrate": "Confirm integration…",
        "worktree.discard": "Discard preview…",
        "stage.pass": "Pass stage",
        "stage.send-back": "Send back",
        "accept.verify": "Verify and prepare preview",
        "merge.discard": "Discard preview",
        "merge.apply": "Apply confirmed integration",
    ]

    var window: XCUIElement { app.windows.matching(identifier: "Coevon").element }

    var table: XCUIElement {
        identified(window.tables, "worktree.table", otherwise: window.tables.element)
    }

    func hasUsableWorktreePanes(_ expectedRows: Int) -> Bool {
        let nativeTable = table
        let detail = element("worktree.detail")
        let viewport = window.scrollViews.containing(.table, identifier: nil).element
        guard nativeTable.exists, viewport.exists, detail.exists else { return false }
        let visibleTable = viewport.frame.intersection(nativeTable.frame)
        let visibleDetail = detail.frame.intersection(window.frame)
        // Content can retain its intrinsic width even when its split pane
        // collapses. Check the clipped left pane as well as the right detail.
        return visibleTable.width >= 240 && visibleDetail.width >= 280
            && visibleTable.maxX <= visibleDetail.minX + 1
            && nativeTable.tableRows.count == expectedRows
    }

    private func identified(_ query: XCUIElementQuery, _ id: String,
                            otherwise fallback: @autoclosure () -> XCUIElement) -> XCUIElement {
        let preferred = query.matching(identifier: id)
        // `element` (unlike firstMatch) requires exactly one match when used.
        return preferred.firstMatch.exists ? preferred.element : fallback()
    }

    func element(_ id: String) -> XCUIElement {
        if let title = Self.buttons[id] {
            return identified(app.buttons, id, otherwise: app.buttons.matching(identifier: title).element)
        }
        switch id {
        case "worktree.detail":
            return identified(window.textViews, id, otherwise: window.textViews.element)
        case "workspace.status":
            // No generic static-text guess for status: the detail contains
            // related stale-test wording and is not the refusal notice.
            return window.staticTexts.matching(identifier: id).element
        case "saved-tests.stage":
            let stages = window.sheets.popUpButtons
            return identified(stages, id, otherwise: stages.element)
        case "saved-tests.cancel":
            let buttons = window.sheets.buttons
            return identified(buttons, id, otherwise: buttons.matching(identifier: "Cancel").element)
        case "stage.checked":
            return identified(app.checkBoxes, id,
                              otherwise: app.checkBoxes.matching(identifier: "I reviewed these exact changes").element)
        case "stage.reason", "merge.message", "retry.reason", "revert.reason":
            // The disposable fixtures require one text input in these native
            // sheets; read-only diff views are not text fields.
            return identified(app.textFields, id, otherwise: window.sheets.textFields.element)
        case "revert.evidence":
            let labels = window.sheets.staticTexts
            let target = labels.matching(NSPredicate(format: "value CONTAINS %@ OR label CONTAINS %@",
                                                       "Target branch:", "Target branch:"))
            return identified(window.sheets.descendants(matching: .any), id, otherwise: target.element)
        default:
            return app.descendants(matching: .any).matching(identifier: id).element
        }
    }

    func text(_ id: String) -> String {
        let field = element(id)
        guard field.exists else { return "" }
        return (field.value as? String) ?? field.label
    }

    func wait(_ description: String, _ predicate: () -> Bool) throws {
        let deadline = ProcessInfo.processInfo.systemUptime + 25
        repeat {
            if predicate() { return }
            RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.1))
        } while ProcessInfo.processInfo.systemUptime < deadline
        // Only the expected native window, never the app-wide AX tree
        // (which includes the system menu and recent items) or screenshots.
        let diagnostics = window.exists ? String(window.debugDescription.prefix(10_000))
            : "Expected Coevon window not exposed; window count: \(app.windows.count)"
        print("AppKit workflow timed out: \(description)\n" + diagnostics)
        throw NSError(domain: "AppKitWorkflow", code: 1, userInfo: [
            NSLocalizedDescriptionKey: "Timed out: \(description)"
        ])
    }

    func waitForText(_ id: String, _ words: String...) throws {
        try wait("show \(words) in \(id)") {
            let shown = text(id)
            return words.allSatisfy { shown.localizedCaseInsensitiveContains($0) }
        }
    }

    func click(_ id: String) throws {
        let control = element(id)
        try wait("enable \(id)") { control.exists && control.isEnabled && control.isHittable }
        control.click()
    }

    private func taskControls(_ name: String, _ id: String) -> [XCUIElement] {
        let nativeTable = table
        return [
            nativeTable.tableRows.matching(identifier: "worktree.row." + id).element,
            nativeTable.staticTexts.matching(identifier: "worktree.task." + id).element,
            nativeTable.staticTexts.matching(identifier: name).element,
        ]
    }

    func select(_ name: String) throws {
        let id = try fixture.id(name)
        let controls = taskControls(name, id)
        var selected: XCUIElement?
        try wait("select task \(name) (\(id))") {
            // Some native rows/labels do not expose AXEnabled (they are
            // not NSControls). The real row click must still take effect.
            selected = controls.first { $0.exists && $0.isHittable }
            return selected != nil
        }
        try XCTUnwrap(selected).click()
        // Validate the bound identity before any test, review, or integration;
        // an equal-looking row from the foreign project is not sufficient.
        try waitForText("worktree.detail", "Task: " + id, "Worktree: " + fixture.tasks + "/" + id + "/work")
    }

    func openSavedTests(_ name: String, round: Int) throws {
        let id = try fixture.id(name)
        try click("worktree.tests")
        let stages = element("saved-tests.stage")
        let sheet = window.sheets.element
        try wait("show the native saved stage picker for \(name)") {
            guard sheet.exists, stages.exists, stages.isEnabled else { return false }
            let labels = sheet.staticTexts.allElementsBoundByIndex.map {
                ($0.value as? String) ?? $0.label
            }.joined(separator: "\n")
            return labels.contains(id) && labels.contains("Round \(round)")
                && labels.contains(fixture.tasks + "/" + id + "/work")
                && labels.contains("does not run tests")
        }
    }

    func diff(_ content: String) throws {
        try click("worktree.diff")
        try waitForText("worktree.detail", "Change preview", content)
    }

    // Report a fixed, run-specific console event instead of writing to the
    // fixture from inside the sandbox. Avoid Foundation's print buffering.
    private func announce(_ name: String) {
        let marker = "COEVON_APPKIT_ORACLE \(fixture.oracleNonce) \(name)"
        XCTContext.runActivity(named: marker) { _ in }
        FileHandle.standardError.write(Data((marker + "\n").utf8))
    }

    /// The shell owns the read-only Git/ledger check. The runner only reads
    /// the corresponding receipt under the already granted fixture path.
    func check(_ phase: OraclePhase) throws {
        let directory = URL(fileURLWithPath: fixture.root).appendingPathComponent("oracle", isDirectory: true)
        let name = "phase-\(nextOracleCheck)-\(phase.rawValue)"
        let reply = directory.appendingPathComponent(name + ".ok", isDirectory: true)
        let failed = directory.appendingPathComponent("failed", isDirectory: true)
        let files = FileManager.default
        guard !files.fileExists(atPath: reply.path) else {
            throw NSError(domain: "AppKitWorkflow", code: 3, userInfo: [
                NSLocalizedDescriptionKey: "Unexpected early receipt for \(name)"
            ])
        }
        announce(name)
        try wait("check Git and journal at \(name)") {
            files.fileExists(atPath: reply.path) || files.fileExists(atPath: failed.path)
        }
        guard !files.fileExists(atPath: failed.path) else {
            throw NSError(domain: "AppKitWorkflow", code: 2, userInfo: [
                NSLocalizedDescriptionKey: "Independent Git/ledger oracle rejected \(name); see the shell log."
            ])
        }
        nextOracleCheck += 1
    }

    func finishChecks() { announce("finished") }
}

final class WorkflowTests: XCTestCase {
    @MainActor
    func testReviewedIntegrationFromPackagedApp() throws {
        continueAfterFailure = false
        let config = try XCTUnwrap(Bundle(for: WorkflowTests.self).url(forResource: "fixture", withExtension: "json"))
        let f = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: config))
        let ui = WindowDriver(f)
        let expectedApp = URL(fileURLWithPath: f.app).resolvingSymlinksInPath()
        let bundleID = "io.github.rockpunkgod.Coevon"
        XCTAssertEqual(Bundle(url: expectedApp)?.bundleIdentifier, bundleID)
        // Never terminate/steer a developer's already-running copy of Coevon.
        XCTAssertTrue(NSRunningApplication.runningApplications(withBundleIdentifier: bundleID).isEmpty,
                      "Close other copies of Coevon before running this disposable UI test.")
        ui.app.launchEnvironment = f.environment
        ui.app.launchArguments = ["--map", f.map, "--repo", f.project]
        ui.app.launch()
        defer { ui.app.terminate() }
        XCTAssertTrue(ui.app.wait(for: .runningForeground, timeout: 15))
        XCTAssertEqual(NSRunningApplication.runningApplications(withBundleIdentifier: bundleID)
            .compactMap { $0.bundleURL?.resolvingSymlinksInPath().path }, [expectedApp.path])
        try ui.wait("show the native Coevon window") { ui.window.exists }
        let localCases = f.cases.keys.filter { $0 != "foreign" }.sorted()
        try ui.wait("display all isolated worktrees and a usable detail pane on first launch") {
            ui.hasUsableWorktreePanes(localCases.count)
        }
        // Inspect every row's actual ID/worktree path, including the task whose
        // title is also used by the foreign fixture. Count plus identities is
        // stronger than absence of an optional foreign AX identifier.
        for name in localCases { try ui.select(name) }

        // Recover only the selected orphan and preserve its exact worktree.
        // These actions do not depend on loading a change stamp or enabling a provider.
        try ui.select("orphan")
        XCTAssertFalse(ui.element("worktree.retry").isEnabled)
        try ui.click("worktree.recover")
        try ui.click("recover.cancel")
        try ui.check(.lifecycleBefore)
        try ui.click("worktree.recover")
        try ui.click("recover.apply")
        try ui.waitForText("worktree.detail", "Round: 1", "Previous process no longer owns the task lease")
        XCTAssertFalse(ui.element("worktree.recover").isEnabled)
        XCTAssertFalse(ui.element("worktree.start").isEnabled)
        try ui.check(.orphanRecovered)

        // A blank or whitespace-only reason cannot create a new round.
        try ui.click("worktree.retry")
        try ui.click("retry.reason")
        let retry = ui.element("retry.apply")
        XCTAssertTrue(retry.exists)
        XCTAssertFalse(retry.isEnabled)
        ui.element("retry.reason").typeText("   ")
        XCTAssertFalse(retry.isEnabled)
        try ui.click("retry.cancel")
        try ui.check(.orphanRecovered)

        try ui.click("worktree.retry")
        try ui.click("retry.reason")
        ui.element("retry.reason").typeText("Rework the interrupted changes.")
        try ui.click("retry.apply")
        try ui.waitForText("worktree.detail", "Round: 2", "Rework the interrupted changes.")
        XCTAssertFalse(ui.element("worktree.start").isEnabled)
        XCTAssertFalse(ui.element("worktree.retry").isEnabled)
        try ui.check(.orphanRetried)

        // A separate returned worktree can rework directly, without touching the orphan.
        try ui.select("returned")
        XCTAssertFalse(ui.element("worktree.recover").isEnabled)
        try ui.click("worktree.retry")
        try ui.click("retry.reason")
        ui.element("retry.reason").typeText("Address the independent review.")
        try ui.click("retry.apply")
        try ui.waitForText("worktree.detail", "Round: 2", "Address the independent review.")
        XCTAssertFalse(ui.element("worktree.start").isEnabled)
        try ui.check(.returnedRetried)

        // The host checks the frozen scope independently of diff, review and
        // acceptance. An unrelated worktree must not inherit this path.
        try ui.select("out-of-scope")
        try ui.wait("show its exact outside file under the host scope observation") {
            let lines = ui.text("worktree.detail").split(separator: "\n").map(String.init)
            guard let scope = lines.firstIndex(of: "Latest host scope check: changes outside the frozen role scope."),
                  lines.indices.contains(scope + 1) else { return false }
            return lines[scope + 1] == "  outside.txt"
        }
        XCTAssertFalse(ui.text("worktree.detail").contains("Change preview"))

        try ui.select("missing")
        try ui.waitForText("worktree.detail", "Latest host scope check: no outside-scope changes reported.")
        XCTAssertFalse(ui.text("worktree.detail").contains("outside.txt"))
        XCTAssertFalse(ui.element("worktree.recover").isEnabled)
        XCTAssertFalse(ui.element("worktree.retry").isEnabled)
        XCTAssertFalse(ui.element("worktree.accept").isEnabled)
        try ui.openSavedTests("missing", round: 1)
        try ui.click("saved-tests.cancel")
        XCTAssertFalse(ui.text("worktree.detail").contains("Recorded tests ·"))
        try ui.openSavedTests("missing", round: 1)
        try ui.click("saved-tests.confirm")
        try ui.waitForText("worktree.detail", "Recorded tests · build (round 1, last read)")
        try ui.wait("missing test has no configured command") {
            let text = ui.text("worktree.detail")
            return text.contains("missing-check") && ["No command set yet", "还没设置命令"].contains { text.contains($0) }
        }
        let reports = f.savedStageReports
        // Stage build is initially suggested and has no tests. The only
        // eligible stage is validate. Both tasks use the same test name,
        // so require the independent archive belonging to each worktree.
        let cases = ["stage-proof-one", "stage-proof-two"]
        XCTAssertEqual(Set(reports.keys), Set(cases))
        for (name, other) in [(cases[0], cases[1]), (cases[1], cases[0])] {
            try ui.select(name)
            XCTAssertFalse(ui.text("worktree.detail").contains("Recorded tests ·"))
            XCTAssertFalse(ui.element("worktree.accept").isEnabled)
            try ui.openSavedTests(name, round: 1)
            try ui.click("saved-tests.confirm")
            try ui.waitForText("worktree.detail", "Recorded tests · validate (round 1, last read)",
                               try XCTUnwrap(reports[name]), "Automated stages disabled")
            try ui.wait("show the recorded validation pass for \(name)") {
                let text = ui.text("worktree.detail")
                return ["Passed", "通过"].contains { text.contains("validate-delivery-file: \($0)") }
            }
            XCTAssertFalse(ui.text("worktree.detail").contains(try XCTUnwrap(reports[other])))
            XCTAssertFalse(ui.element("worktree.start").isEnabled)
            XCTAssertFalse(ui.element("worktree.accept").isEnabled)
            XCTAssertFalse(ui.element("worktree.integrate").isEnabled)
        }
        try ui.select(cases[0])
        XCTAssertFalse(ui.text("worktree.detail").contains("Recorded tests ·"))
        try ui.check(.unchanged)

        try ui.select("stale")
        XCTAssertFalse(ui.text("worktree.detail").contains("missing-check"))
        try ui.openSavedTests("stale", round: 1)
        try ui.click("saved-tests.confirm")
        try ui.waitForText("worktree.detail", "Recorded tests · build (round 1, last read)")
        try ui.wait("previous review has expired on this worktree") {
            let text = ui.text("worktree.detail")
            return text.contains("stale-check") && ["Out of date", "已过期"].contains { text.contains($0) }
        }
        try ui.diff("edited after the test and independent review")
        let accept = ui.element("worktree.accept")
        XCTAssertTrue(accept.exists)
        if accept.isEnabled {
            // Some releases block the expired proof at the host rather than
            // disabling the form. Require the actual refusal, not a sleep.
            try ui.click("worktree.accept")
            let oldStatus = ui.text("workspace.status").lowercased()
            try ui.click("accept.verify")
            try ui.wait("refuse the expired proof") {
                let value = ui.text("workspace.status").lowercased()
                return value != oldStatus && ["expired", "out of date", "changed", "stale",
                                              "doesn't match", "no longer", "mismatch", "已过期", "已变化", "不匹配"].contains { value.contains($0) }
            }
        }
        XCTAssertFalse(ui.element("worktree.integrate").isEnabled)
        try ui.check(.unchanged)

        // A and B both dispatch stage "build" but their read-only history is
        // different. On A, unlike the saved delivery, live bytes were edited.
        try ui.click("worktree.history")
        try ui.waitForText("history.task", f.id("stale"), "Round: 1")
        try ui.waitForText("history.page", "Latest journal entries", "Page 1 of 2")
        try ui.waitForText("history.log", "Stale history observation 30")
        XCTAssertFalse(ui.text("history.log").contains("Stale history observation 01"))
        try ui.click("history.older")
        try ui.waitForText("history.page", "Earlier journal entries", "Page 2 of 2")
        try ui.waitForText("history.log", "Stale history observation 01")
        XCTAssertFalse(ui.text("history.log").contains("Stale history observation 30"))
        try ui.click("history.newer")
        try ui.waitForText("history.log", "Stale history observation 30")
        try ui.click("history.earliest")
        try ui.waitForText("history.log", "Stale history observation 01")
        try ui.click("history.latest")
        try ui.waitForText("history.log", "Stale history observation 30")
        try ui.click("history.read-stage")
        try ui.waitForText("history.diff-heading", "Stage build delivery changes", "historical")
        try ui.waitForText("history.diff", "stale.txt", "+synthetic delivery: stale")
        XCTAssertFalse(ui.text("history.diff").contains("edited after the test and independent review"))
        try ui.check(.historyRead)
        try ui.click("history.close")
        try ui.wait("keep a same-task archived snapshot out of the current worktree and review proof") {
            let shown = ui.text("worktree.detail")
            return !ui.element("history.close").exists
                && shown.contains("Current worktree changes are not verified")
                && !shown.contains("Change preview") && !shown.contains("+synthetic delivery: stale")
                && !ui.element("worktree.accept").isEnabled
        }
        try ui.diff("edited after the test and independent review")
        XCTAssertFalse(ui.text("worktree.detail").contains("+synthetic delivery: stale"))

        try ui.select("missing")
        try ui.click("worktree.history")
        try ui.waitForText("history.task", f.id("missing"), "Round: 1")
        try ui.waitForText("history.log", "Missing history observation 01")
        XCTAssertFalse(ui.text("history.log").contains("Stale history observation"))
        XCTAssertFalse(ui.element("history.older").isEnabled)
        try ui.waitForText("history.diff", "Select a stage and read its saved delivery")
        try ui.click("history.read-stage")
        try ui.waitForText("history.diff", "missing.txt", "+synthetic delivery: missing")
        XCTAssertFalse(ui.text("history.diff").contains("stale.txt"))
        try ui.check(.historyRead)
        try ui.click("history.close")

        // Returning to A must not carry either B's historical display or A's
        // old current-read marker, even though the task ID/round are unchanged.
        try ui.select("stale")
        let returnedToA = ui.text("worktree.detail")
        XCTAssertFalse(returnedToA.contains("Change preview"))
        XCTAssertFalse(returnedToA.contains("+synthetic delivery: missing"))
        XCTAssertFalse(returnedToA.contains("+synthetic delivery: stale"))
        try ui.click("worktree.history")
        try ui.waitForText("history.task", f.id("stale"), "Round: 1")
        try ui.waitForText("history.diff", "Select a stage and read its saved delivery")
        XCTAssertFalse(ui.text("history.diff").contains("+synthetic delivery: missing"))
        try ui.click("history.close")

        // Manual role "audit" independently reviews an existing delivery. No
        // model or unverified executor participates. A stage review alone must
        // never accept the task, commit a file, or change the target repository.
        try ui.select("not-applicable")
        try ui.diff("synthetic delivery: not-applicable")
        XCTAssertTrue(ui.element("worktree.manual").isEnabled)
        try ui.click("worktree.history")
        try ui.waitForText("history.diff", "No saved change snapshot for this task")
        XCTAssertFalse(ui.element("history.read-stage").isEnabled)
        try ui.click("history.close")
        try ui.wait("history alone cannot retain a previously verified live snapshot") {
            !ui.element("history.close").exists && !ui.element("worktree.manual").isEnabled
        }
        try ui.diff("synthetic delivery: not-applicable")
        try ui.click("worktree.manual")
        let passStage = ui.element("stage.pass")
        let sendBack = ui.element("stage.send-back")
        try ui.wait("keep both stage decisions disabled while the sheet is empty") {
            passStage.exists && sendBack.exists && !passStage.isEnabled && !sendBack.isEnabled
        }
        try ui.click("stage.reason")
        let reason = "Compared the displayed changes."
        ui.element("stage.reason").typeText(reason)
        try ui.wait("keep the unfinished draft in the same sheet without enabling a decision") {
            ui.text("stage.reason") == reason && !passStage.isEnabled && !sendBack.isEnabled
        }
        ui.app.typeKey(XCUIKeyboardKey.return, modifierFlags: [])
        try ui.wait("Return commits the edit without closing or arming the incomplete sheet") {
            passStage.exists && sendBack.exists && !passStage.isEnabled && !sendBack.isEnabled
                && ui.text("stage.reason") == reason
        }
        try ui.click("stage.checked")
        try ui.wait("enable both decisions for the complete draft") {
            passStage.isEnabled && sendBack.isEnabled && ui.text("stage.reason") == reason
        }
        try ui.click("stage.reason")
        ui.app.typeKey(XCUIKeyboardKey.return, modifierFlags: [])
        try ui.wait("Return keeps the completed draft open without submitting") {
            passStage.exists && sendBack.exists && passStage.isEnabled && sendBack.isEnabled
                && ui.text("stage.reason") == reason
        }
        try ui.check(.unchanged) // Neither Return submitted a decision.
        try ui.click("stage.checked")
        try ui.wait("unchecking revokes both actions without losing the draft") {
            !passStage.isEnabled && !sendBack.isEnabled && ui.text("stage.reason") == reason
        }
        try ui.click("stage.checked")
        try ui.click("stage.pass")
        try ui.waitForText("worktree.detail", "Review: passed")
        try ui.check(.reviewed)
        if !accept.isEnabled { try ui.diff("synthetic delivery: not-applicable") }
        try ui.click("worktree.accept")
        try ui.check(.reviewed) // Showing a final-acceptance sheet is not assent.
        try ui.click("accept.verify")
        try ui.waitForText("worktree.detail", "integration snapshot", "qa-ledger", "not-applicable.txt")
        let integrationReminder = "Acceptance receipt recorded. No integration preview is open."
        XCTAssertFalse(ui.text("worktree.detail").contains(integrationReminder))
        try ui.check(.preview)

        // Discard the first accepted preview: acceptance still must not merge.
        try ui.click("worktree.discard")
        try ui.click("merge.discard")
        try ui.wait("discard the snapshot without applying it") {
            let shown = ui.text("worktree.detail")
            return !shown.isEmpty && !shown.contains("Verified integration snapshot")
                && !ui.element("worktree.discard").isEnabled
        }
        try ui.check(.preview)
        try ui.waitForText("worktree.detail", integrationReminder, "Prepare merge preview",
                           "Nothing is applied until you separately review and confirm.")
        XCTAssertFalse(ui.element("worktree.integrate").isEnabled)
        if !ui.element("worktree.preview").isEnabled { try ui.diff("synthetic delivery: not-applicable") }
        try ui.waitForText("worktree.detail", "Choose Prepare merge preview to review the current snapshot.")
        try ui.click("worktree.preview")
        try ui.waitForText("worktree.detail", "integration snapshot", "qa-ledger", "not-applicable.txt")

        // Quit the exact disposable app through its ordinary menu shortcut.
        // The accepted task lives in the ledger; a process-local form and
        // independently read changes must not survive a cold launch.
        let beforeQuit = NSRunningApplication.runningApplications(withBundleIdentifier: bundleID)
        XCTAssertEqual(beforeQuit.count, 1)
        XCTAssertEqual(beforeQuit.compactMap { $0.bundleURL?.resolvingSymlinksInPath().path }, [expectedApp.path])
        let previousPID = try XCTUnwrap(beforeQuit.first).processIdentifier
        ui.app.typeKey("q", modifierFlags: .command)
        try ui.wait("normally quit the first app and close its host") {
            ui.app.state == .notRunning
                && NSRunningApplication.runningApplications(withBundleIdentifier: bundleID).isEmpty
        }
        ui.app.launch()
        XCTAssertTrue(ui.app.wait(for: .runningForeground, timeout: 15))
        let reopened = NSRunningApplication.runningApplications(withBundleIdentifier: bundleID)
        XCTAssertEqual(reopened.count, 1)
        XCTAssertEqual(reopened.compactMap { $0.bundleURL?.resolvingSymlinksInPath().path }, [expectedApp.path])
        XCTAssertNotEqual(try XCTUnwrap(reopened.first).processIdentifier, previousPID)
        try ui.wait("restore usable worktree panes in a new app process") {
            ui.hasUsableWorktreePanes(localCases.count)
        }
        try ui.select("not-applicable")
        try ui.waitForText("worktree.detail", integrationReminder, "Choose Load changes, then Prepare merge preview.")
        XCTAssertFalse(ui.text("worktree.detail").contains("Change preview"))
        XCTAssertFalse(ui.text("worktree.detail").contains("Verified integration snapshot"))
        XCTAssertFalse(ui.element("worktree.preview").isEnabled)
        XCTAssertFalse(ui.element("worktree.integrate").isEnabled)
        XCTAssertFalse(ui.element("worktree.discard").isEnabled)

        try ui.diff("synthetic delivery: not-applicable")
        try ui.waitForText("worktree.detail", "Choose Prepare merge preview to review the current snapshot.")
        XCTAssertFalse(ui.element("worktree.integrate").isEnabled)
        try ui.click("worktree.preview")
        try ui.waitForText("worktree.detail", "integration snapshot", "qa-ledger", "not-applicable.txt")
        XCTAssertFalse(ui.text("worktree.detail").contains(integrationReminder))
        if !ui.element("worktree.integrate").isEnabled { try ui.diff("synthetic delivery: not-applicable") }
        try ui.click("worktree.integrate")
        let message = ui.element("merge.message")
        XCTAssertTrue(message.waitForExistence(timeout: 10))
        XCTAssertEqual(message.value as? String ?? "", "")
        XCTAssertFalse(ui.element("merge.apply").isEnabled, "A blank integration note must not be submitted.")
        try ui.check(.preview) // Neither preview nor opening the apply sheet changes Git.
        try ui.click("merge.message")
        message.typeText("Apply exact AppKit fixture")
        try ui.click("merge.apply")
        try ui.waitForText("worktree.detail", "Outcome:", "Commit:", "Scope evidence: archived final review.")
        XCTAssertFalse(ui.text("worktree.detail").contains("no outside-scope changes reported."))
        try ui.check(.merged)
        let commitLabel = "Commit: "
        let originalCommitLine = try XCTUnwrap(ui.text("worktree.detail").split(separator: "\n")
            .first(where: { $0.hasPrefix(commitLabel) }))
        let originalIntegration = String(originalCommitLine.dropFirst(commitLabel.count))
        XCTAssertTrue([40, 64].contains(originalIntegration.count) && originalIntegration.allSatisfy { $0.isHexDigit })

        // Preparing, opening and cancelling a revert never touches the landed target.
        try ui.click("worktree.prepare-revert")
        try ui.click("worktree.review-revert")
        try ui.waitForText("revert.evidence", "Target branch: qa-ledger", "Prepared commit:", "not-applicable.txt")
        try ui.click("revert.reason")
        let apply = ui.element("revert.apply")
        XCTAssertTrue(apply.exists)
        XCTAssertFalse(apply.isEnabled)
        ui.element("revert.reason").typeText("   ")
        XCTAssertFalse(apply.isEnabled)
        try ui.check(.revertPreview)
        try ui.click("revert.cancel")
        try ui.wait("discard the cancelled revert preview") {
            ui.element("worktree.prepare-revert").isEnabled && !ui.element("worktree.review-revert").isEnabled
        }
        try ui.check(.revertCancelled)

        // A preview cannot survive a change of selection or apply to another worktree.
        try ui.click("worktree.prepare-revert")
        try ui.waitForText("worktree.detail", "Prepared revert preview", "not-applicable.txt")
        try ui.check(.revertPreview)
        try ui.select("missing")
        XCTAssertFalse(ui.element("worktree.prepare-revert").isEnabled)
        XCTAssertFalse(ui.element("worktree.review-revert").isEnabled)
        try ui.check(.revertCancelled)

        // Reopen the original landed task, normally without a diff stamp.
        // Confirm the new preview explicitly and verify the actual detached commit lands.
        try ui.select("not-applicable")
        XCTAssertFalse(ui.element("worktree.review-revert").isEnabled)
        try ui.click("worktree.prepare-revert")
        try ui.click("worktree.review-revert")
        try ui.waitForText("revert.evidence", "Target branch: qa-ledger", "not-applicable.txt")
        try ui.click("revert.reason")
        ui.element("revert.reason").typeText("Undo this integration without rewriting history.")
        try ui.check(.revertPreview)
        try ui.click("revert.apply")
        // The packaged host can localize its outcome independently of
        // AppKit's labels. Require a full terminal line and the exact original SHA.
        try ui.wait("show the terminal revert of the original integration") {
            let rows = ui.text("worktree.detail").split(separator: "\n").map(String.init)
            return (rows.contains("Outcome: Reverted") || rows.contains("Outcome: 已撤回"))
                && rows.contains("Original integration: \(originalIntegration)")
        }
        try ui.waitForText("worktree.detail", "Scope evidence: archived final review.")
        XCTAssertFalse(ui.text("worktree.detail").contains("no outside-scope changes reported."))
        XCTAssertFalse(ui.element("worktree.prepare-revert").isEnabled)
        XCTAssertFalse(ui.element("worktree.review-revert").isEnabled)
        try ui.check(.reverted)

        // A zero-test Xcode exit is not success. The shell requires this
        // final event, after each intermediate check and final Git proof.
        ui.finishChecks()
    }
}
