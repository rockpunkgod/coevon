import AppKit
import Darwin
import XCTest

private struct Fixture: Decodable {
    struct Worktree: Decodable {
        let id, worktree, line: String
    }
    let app, root, project, map, oracleNonce: String
    let environment: [String: String]
    let cases: [String: Worktree]
}

private func canonicalFixturePath(_ path: String) throws -> String {
    // Match Python Path.resolve(): Foundation's file URL resolver can strip /private.
    guard path.hasPrefix("/"), !path.utf8.contains(0),
          let resolved = path.withCString({ Darwin.realpath($0, nil) }) else {
        throw NSError(domain: "CoevonWorktreeReportUI", code: 2, userInfo: [
            NSLocalizedDescriptionKey: "Could not resolve the staged fixture path.",
        ])
    }
    defer { Darwin.free(resolved) }
    return String(cString: resolved)
}

@MainActor
private final class ReportUI {
    let app: XCUIApplication
    private let deadline = ProcessInfo.processInfo.systemUptime + 170

    init(_ url: URL) { app = XCUIApplication(url: url) }

    private var window: XCUIElement { app.windows.matching(identifier: "Coevon · Feature Map — macOS Preview").element }
    private var diff: XCUIElement { window.buttons["GuideTaskRefreshDiff"] }
    private var viewReport: XCUIElement { window.buttons["View Report"] }
    private var body: String {
        text(window.descendants(matching: .any).matching(identifier: "GuideInspector").firstMatch)
    }

    private func text(_ element: XCUIElement) -> String {
        guard element.exists else { return "" }
        return [element.value as? String, element.label].compactMap { $0 }.joined(separator: "\n")
    }

    private func usable(_ element: XCUIElement) -> Bool { element.exists && element.isEnabled && element.isHittable }

    private func usableDiff(named name: String) -> Bool {
        let button = diff
        return usable(button) && (button.title == name || button.label == name)
    }

    private func wait(_ description: String, until predicate: () -> Bool) throws {
        let end = min(deadline, ProcessInfo.processInfo.systemUptime + 20)
        while ProcessInfo.processInfo.systemUptime < end {
            if predicate() { return }
            RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.10))
        }
        throw NSError(domain: "CoevonWorktreeReportUI", code: 1, userInfo: [
            NSLocalizedDescriptionKey: "Timed out waiting for \(description).",
        ])
    }

    // Fixed, run-specific observations. The original fixture owner changes only
    // its pre-bound synthetic file. XCTest never gets filesystem write access.
    func announce(_ phase: String, nonce: String) {
        let marker = "COEVON_WORKTREE_REPORT \(nonce) \(phase)"
        XCTContext.runActivity(named: marker) { _ in }
        FileHandle.standardError.write(Data((marker + "\n").utf8))
    }

    func awaitOwnerEdit(_ source: URL, expected: Data) throws {
        try wait("the owner to update its disposable source fixture") {
            (try? Data(contentsOf: source)) == expected
        }
    }

    func openReports() throws {
        let open = window.buttons["GuideReports"]
        let coverage = window.staticTexts["GuideCoverage"]
        // The toolbar is visible before the Host handshake and map loading.
        // A click before the ordinary guide has loaded can be reset by openProject.
        try wait("the loaded feature map and reports control") {
            let current = self.text(coverage)
            return self.usable(open) && current.contains(" features · ") && current.contains(" read · ")
        }
        open.click()
    }

    func select(_ selected: Fixture.Worktree, hides oldLine: String) throws {
        let picker = window.popUpButtons["GuideTaskPicker"]
        try wait("the task selector") { self.usable(picker) }
        picker.click()
        let prefix = "\(selected.id) · round 1 · "
        // NSMenuItem's displayed title is not necessarily its accessibility label.
        let matches = app.menuItems.matching(NSPredicate(
            format: "title BEGINSWITH %@ OR label BEGINSWITH %@", prefix, prefix))
        do {
            try wait("one exact ID and round in the menu") {
                matches.count == 1 && self.usable(matches.element)
            }
        } catch {
            throw NSError(domain: "CoevonWorktreeReportUI", code: 2, userInfo: [
                NSLocalizedDescriptionKey: "Task menu selection timed out: \(app.menuItems.count) items, \(matches.count) exact matches.",
            ])
        }
        matches.element.click()
        try wait("the new selection with no prior report") {
            self.usable(self.viewReport) && !self.diff.exists && !self.body.components(separatedBy: "\n").contains(oldLine)
        }
        viewReport.click()
        try wait("the exact selected worktree and round without a cached diff") {
            let title = self.text(self.window.staticTexts["GuideInspectorTitle"])
            let report = self.body
            return self.usable(self.diff)
                && title.contains(" · \(selected.id) · round 1")
                && report.contains("Worktree: \(selected.worktree)")
                && !report.contains("Recorded Git diff preview")
        }
    }

    func read(_ bound: Fixture.Worktree, refresh: Bool, expected: String, excludes: [String]) throws {
        try wait(refresh ? "Refresh Diff" : "Read Diff") {
            self.usableDiff(named: refresh ? "Refresh Diff" : "Read Diff")
        }
        diff.click()
        try wait("the bound diff marker and no other task markers") {
            let body = self.body
            let lines = body.components(separatedBy: "\n")
            let title = self.text(self.window.staticTexts["GuideInspectorTitle"]).components(separatedBy: "\n")
            return self.usableDiff(named: "Refresh Diff")
                // Wait for checking→ready as well as the reply. The task frame
                // rebuilds the picker; do not open its menu while that is still pending.
                && title.contains(where: { $0.hasSuffix(" · \(bound.id) · round 1") })
                && lines.contains("Worktree: \(bound.worktree)")
                && body.contains("Current scope: ") && body.contains("Recorded Git diff preview")
                && lines.contains(expected)
                && excludes.allSatisfy { !lines.contains($0) }
        }
    }
}

final class WorktreeReportTests: XCTestCase {
    @MainActor
    func testReadsAndRefreshesBoundDiff() throws {
        continueAfterFailure = false
        let fixtureFile = try XCTUnwrap(Bundle(for: WorktreeReportTests.self).url(forResource: "fixture", withExtension: "json"))
        let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: fixtureFile))
        let root = URL(fileURLWithPath: fixture.root, isDirectory: true)
        XCTAssertEqual(try canonicalFixturePath(fixture.root), fixture.root)
        XCTAssertTrue(root.lastPathComponent.hasPrefix("coevon-appkit-worktree-report-"))
        // Regression: even Foundation's shortened spelling names this same staged root.
        XCTAssertEqual(try canonicalFixturePath(root.resolvingSymlinksInPath().path), fixture.root)

        let project = fixture.root + "/ledger/project"
        let map = project + "/docs/arch-map.json"
        XCTAssertEqual(project, fixture.project)
        XCTAssertEqual(map, fixture.map)
        XCTAssertEqual(try canonicalFixturePath(project), project)
        XCTAssertEqual(try canonicalFixturePath(map), map)
        let first = try XCTUnwrap(fixture.cases["missing"])
        let second = try XCTUnwrap(fixture.cases["stale"])
        XCTAssertNotEqual(first.id, second.id)
        let taskRoot = fixture.root + "/ledger/tasks"
        XCTAssertEqual(fixture.environment["ARCHMAP_TASK_ROOT"], taskRoot)
        XCTAssertEqual(try canonicalFixturePath(taskRoot), taskRoot)
        for task in [first, second] {
            XCTAssertTrue(task.id.hasPrefix("run-") && !task.id.contains("/"))
            let path = taskRoot + "/\(task.id)/work"
            XCTAssertEqual(path, task.worktree)
            XCTAssertEqual(try canonicalFixturePath(path), path)
        }

        XCTAssertEqual(try canonicalFixturePath(fixture.app), fixture.app)
        let url = URL(fileURLWithPath: fixture.app, isDirectory: true)
        let identifier = "org.coevon.desktop"
        XCTAssertEqual(Bundle(url: url)?.bundleIdentifier, identifier)
        XCTAssertTrue(NSRunningApplication.runningApplications(withBundleIdentifier: identifier).isEmpty,
                      "Only the exact staged preview may run in this smoke test")
        let ui = ReportUI(url)
        ui.app.launchArguments = ["--repo", fixture.project, "--map", fixture.map]
        ui.app.launchEnvironment = fixture.environment
        ui.app.launch()
        defer { if ui.app.state != .notRunning { ui.app.terminate() } }
        XCTAssertTrue(ui.app.wait(for: .runningForeground, timeout: 15))
        let running = NSRunningApplication.runningApplications(withBundleIdentifier: identifier)
        XCTAssertEqual(running.count, 1)
        let runningPath = try XCTUnwrap(running.first?.bundleURL?.path)
        XCTAssertEqual(try canonicalFixturePath(runningPath), fixture.app)
        try ui.openReports()
        let newLine = "refreshed only in the disposable AppKit source fixture"

        try ui.select(first, hides: second.line)
        try ui.read(first, refresh: false, expected: first.line, excludes: [second.line, "+" + newLine])
        try ui.select(second, hides: first.line)
        try ui.read(second, refresh: false, expected: second.line, excludes: [first.line, "+" + newLine])
        try ui.select(first, hides: second.line)
        try ui.read(first, refresh: false, expected: first.line, excludes: [second.line, "+" + newLine])

        // Only the Python owner may change its synthetic file; the UI runner reads it.
        let sourcePath = first.worktree + "/missing.txt"
        XCTAssertEqual(try canonicalFixturePath(sourcePath), sourcePath)
        let source = URL(fileURLWithPath: sourcePath)
        XCTAssertEqual(try Data(contentsOf: source), Data("synthetic delivery: missing\n".utf8))
        ui.announce("before-refresh", nonce: fixture.oracleNonce)
        try ui.awaitOwnerEdit(source, expected: Data((newLine + "\n").utf8))
        try ui.read(first, refresh: true, expected: "+" + newLine, excludes: [first.line, second.line])

        ui.app.terminate()
        XCTAssertTrue(ui.app.wait(for: .notRunning, timeout: 15))
        // This scoped receipt attests GUI termination, not the Rust sidecar exit.
        ui.announce("ui-stopped", nonce: fixture.oracleNonce)
    }
}
