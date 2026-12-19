import AppKit
import XCTest

// A separate XCTest runner. The only interactions with the app are its normal
// launch arguments, accessibility elements and keyboard; no host RPC or in-app
// test hook can substitute for a displayed and confirmed native control.
private struct Fixture: Decodable {
    let app: String
    let root: String
    let project: String
    let map: String
    let tasks: String
    let cases: [String: String]
    let environment: [String: String]
    let python: String
    let oracle: String

    func id(_ name: String) throws -> String { try XCTUnwrap(cases[name]) }
}

@MainActor
private final class WindowDriver {
    let app: XCUIApplication
    let fixture: Fixture
    let source: URL
    init(_ fixture: Fixture, _ source: URL) {
        self.fixture = fixture
        self.source = source
        self.app = XCUIApplication(url: URL(fileURLWithPath: fixture.app))
    }

    func element(_ id: String) -> XCUIElement {
        app.descendants(matching: .any).matching(identifier: id).firstMatch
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
        throw NSError(domain: "AppKitWorkflow", code: 1, userInfo: [
            NSLocalizedDescriptionKey: "Timed out: \(description)\n\(app.debugDescription)"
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

    func select(_ name: String) throws {
        let id = try fixture.id(name)
        let row = "worktree.row." + id
        let cell = "worktree.task." + id
        try wait("select task \(id)") {
            [cell, row].contains { key in
                let view = element(key)
                return view.exists && view.isEnabled && view.isHittable
            }
        }
        let title = element(cell)
        try click(title.exists && title.isEnabled && title.isHittable ? cell : row)
        try waitForText("worktree.detail", id, fixture.tasks + "/" + id + "/work")
    }

    func diff(_ content: String) throws {
        try click("worktree.diff")
        try waitForText("worktree.detail", "Change preview", content)
    }

    /// The independent oracle makes *read-only* Git and ledger checks in the
    /// six generated fixture worktrees. It never advances the product state.
    func check(_ phase: String) throws {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: fixture.python)
        process.arguments = ["-I", "-B", fixture.oracle, "check", source.path, phase]
        try process.run()
        process.waitUntilExit()
        XCTAssertEqual(process.terminationStatus, 0, phase)
    }
}

final class WorkflowTests: XCTestCase {
    @MainActor
    func testReviewedIntegrationFromPackagedApp() throws {
        continueAfterFailure = false
        let config = try XCTUnwrap(Bundle(for: WorkflowTests.self).url(forResource: "fixture", withExtension: "json"))
        let f = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: config))
        let ui = WindowDriver(f, config)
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
        XCTAssertTrue(ui.element("worktree.table").waitForExistence(timeout: 15))
        let foreign = try f.id("foreign")
        try ui.wait("list every task from the current project") {
            f.cases.filter { $0.key != "foreign" }.allSatisfy {
                ui.element("worktree.row." + $0.value).exists || ui.element("worktree.task." + $0.value).exists
            }
        }
        XCTAssertFalse(ui.element("worktree.task." + foreign).exists || ui.element("worktree.row." + foreign).exists)
        try ui.select("missing")
        XCTAssertFalse(ui.element("worktree.accept").isEnabled)
        try ui.click("worktree.tests")
        try ui.wait("missing test has no configured command") {
            let text = ui.text("worktree.detail")
            return text.contains("missing-check") && ["No command set yet", "还没设置命令"].contains { text.contains($0) }
        }
        try ui.check("unchanged")

        try ui.select("stale")
        XCTAssertFalse(ui.text("worktree.detail").contains("missing-check"))
        try ui.click("worktree.tests")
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
            let oldStatus = ui.text("workspace.status")
            try ui.click("accept.verify")
            try ui.wait("refuse the expired proof") {
                let value = ui.text("workspace.status").lowercased()
                return value != oldStatus && ["expired", "out of date", "changed", "stale",
                                              "doesn't match", "no longer", "mismatch", "已过期", "已变化", "不匹配"].contains { value.contains($0) }
            }
        }
        XCTAssertFalse(ui.element("worktree.integrate").isEnabled)
        try ui.check("unchanged")

        // Manual role "audit" independently reviews an existing delivery. No
        // model or unverified executor participates. A stage review alone must
        // never accept the task, commit a file, or change the target repository.
        try ui.select("not-applicable")
        try ui.diff("synthetic delivery: not-applicable")
        try ui.click("worktree.manual")
        try ui.click("stage.pass")
        try ui.waitForText("workspace.status", "enter a review reason")
        try ui.check("unchanged") // An empty manual decision is not evidence.
        try ui.click("worktree.manual")
        try ui.click("stage.checked")
        try ui.click("stage.reason")
        ui.element("stage.reason").typeText("Compared the displayed changes.")
        try ui.click("stage.pass")
        try ui.waitForText("worktree.detail", "Review: passed")
        try ui.check("reviewed")
        if !accept.isEnabled { try ui.diff("synthetic delivery: not-applicable") }
        try ui.click("worktree.accept")
        try ui.check("reviewed") // Showing a final-acceptance sheet is not assent.
        try ui.click("accept.verify")
        try ui.waitForText("worktree.detail", "integration snapshot", "qa-ledger", "not-applicable.txt")
        try ui.check("preview")

        // Discard the first accepted preview: acceptance still must not merge.
        try ui.click("worktree.discard")
        try ui.click("merge.discard")
        try ui.wait("discard the snapshot without applying it") { !ui.element("worktree.discard").isEnabled }
        try ui.check("preview")
        if !ui.element("worktree.preview").isEnabled { try ui.diff("synthetic delivery: not-applicable") }
        try ui.click("worktree.preview")
        try ui.waitForText("worktree.detail", "integration snapshot", "qa-ledger", "not-applicable.txt")
        if !ui.element("worktree.integrate").isEnabled { try ui.diff("synthetic delivery: not-applicable") }
        try ui.click("worktree.integrate")
        let message = ui.element("merge.message")
        XCTAssertTrue(message.waitForExistence(timeout: 10))
        XCTAssertEqual(message.value as? String ?? "", "")
        XCTAssertFalse(ui.element("merge.apply").isEnabled, "A blank integration note must not be submitted.")
        try ui.check("preview") // Neither preview nor opening the apply sheet changes Git.
        try ui.click("merge.message")
        message.typeText("Apply exact AppKit fixture")
        try ui.click("merge.apply")
        try ui.waitForText("worktree.detail", "Outcome:", "Commit:")
        try ui.check("merged")

        // The launcher requires this and rechecks the final Git state; success
        // from xcodebuild with zero discovered tests is not a passing smoke run.
        try Data("passed\n".utf8).write(to: URL(fileURLWithPath: f.root).appendingPathComponent("finished"),
                                       options: .withoutOverwriting)
    }
}
