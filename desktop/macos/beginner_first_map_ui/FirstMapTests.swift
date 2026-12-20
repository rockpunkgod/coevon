import AppKit
import XCTest

// A separate native UI test runner. Use exactly the staged application, its
// normal launch, and the same controls as an operator. Do not send host RPC.
private struct Fixture: Decodable {
    let app, sourceParent, cancel, confirmed: String
    let environment: [String: String]
}

private enum SourceFlow: String { case cancel, confirm }

// Same supported activity + direct stderr pattern as the AppKit worktree
// oracle. Keep markers fixed, with no paths, credentials, or filesystem writes.
@MainActor
private func announce(_ phase: String) {
    let marker = "COEVON_FIRST_MAP_PHASE \(phase)"
    FileHandle.standardError.write(Data((marker + "\n").utf8))
    XCTContext.runActivity(named: marker) { _ in }
}

@MainActor
private final class Driver {
    let app: XCUIApplication
    private let windowTitle = "Coevon · Feature Map — macOS Preview"
    private let pickerAction = "Choose Source Folder"
    private let draftAction = "Create Offline Draft"
    // A single budget for the native flow, not one full budget per lookup.
    // Python's existing outer deadline still guards a blocked XCTest RPC.
    private let deadline = ProcessInfo.processInfo.systemUptime + 180

    init(_ url: URL) { app = XCUIApplication(url: url) }

    var window: XCUIElement { app.windows.matching(identifier: windowTitle).element }

    private func isUsable(_ control: XCUIElement) -> Bool {
        control.exists && control.isEnabled && control.isHittable
    }

    private func staticValue(_ control: XCUIElement) -> String {
        [control.value as? String, control.label].compactMap { $0 }.joined(separator: "\n")
    }

    func wait(_ activity: String, timeout: TimeInterval = 22, detail: (() -> String)? = nil, until: () -> Bool) throws {
        let end = min(deadline, ProcessInfo.processInfo.systemUptime + timeout)
        while ProcessInfo.processInfo.systemUptime < end {
            if until(), ProcessInfo.processInfo.systemUptime <= end { return }
            let remaining = end - ProcessInfo.processInfo.systemUptime
            if remaining > 0 {
                RunLoop.current.run(until: Date(timeIntervalSinceNow: min(0.14, remaining)))
            }
        }
        // Do not make another potentially blocking AX call to explain a timeout.
        let observed = detail?() ?? "The last checkpoint was not confirmed."
        throw NSError(domain: "CoevonFirstMapUI", code: 1, userInfo: [
            NSLocalizedDescriptionKey: "Timed out trying to \(activity).\n\(observed)"
        ])
    }

    private func click(_ control: XCUIElement, _ name: String) throws {
        try wait("enable \(name)") { self.isUsable(control) }
        control.click()
    }

    private var reviewSheet: XCUIElement {
        // Bind cancellation/confirmation to this NSAlert rather than to a
        // similarly named button in another window or in the file picker.
        window.sheets.containing(.button, identifier: draftAction).element
    }

    func chooseSource(parent: String, folder: String, flow: SourceFlow) throws {
        func phase(_ name: String) { announce("\(flow.rawValue)-\(name)") }
        phase("opening-picker")
        let intake = window.buttons.matching(identifier: "GuideOpenSource").element
        try click(intake, "Open Source Folder")
        let picker = window.sheets.containing(.button, identifier: pickerAction).element
        let choose = picker.buttons.matching(identifier: pickerAction).element
        try wait("show the native folder picker") { picker.exists && choose.exists }
        phase("picker-visible")

        // The native chooser can represent Go to Folder as a subsidiary
        // sheet or popover. Exclude inputs already visible in these modal
        // surfaces (such as the ordinary file picker search box).
        let pathFields = [window.sheets.textFields, window.sheets.searchFields, window.sheets.comboBoxes,
                          window.popovers.textFields, window.popovers.searchFields, window.popovers.comboBoxes]
        func identity(_ field: XCUIElement) -> String {
            if !field.identifier.isEmpty || !field.label.isEmpty {
                return "\(field.elementType.rawValue):\(field.identifier):\(field.label)"
            }
            return "\(field.elementType.rawValue):\(field.frame)"
        }
        let existing = Set(pathFields.flatMap { $0.allElementsBoundByIndex.filter(\.exists).map(identity) })
        func newEditors(in query: XCUIElementQuery) -> [XCUIElement] {
            query.allElementsBoundByIndex.filter { self.isUsable($0) && !existing.contains(identity($0)) }
        }

        phase("sending-go-to-shortcut")
        app.typeKey("g", modifierFlags: [.command, .shift])
        phase("looking-for-go-to-input")
        var navigationField: XCUIElement?
        var observedEditorCounts: [Int] = []
        try wait("find the new native Go to Folder field", detail: {
            "New editor counts for queried text/search/combo roles: \(observedEditorCounts)."
        }) {
            // Keep the exact former role order and uniqueness requirement,
            // but don't traverse unused roles after the editor is found.
            observedEditorCounts = []
            for role in 0..<3 {
                let matches = newEditors(in: pathFields[role]) + newEditors(in: pathFields[role + 3])
                let unique = Dictionary(grouping: matches) { "\(identity($0)):\($0.frame)" }
                observedEditorCounts.append(unique.count)
                guard unique.count <= 1 else { return false }
                if let only = unique.values.first?.first { navigationField = only; return true }
            }
            return false
        }
        let pathField = try XCTUnwrap(navigationField)
        phase("clicking-go-to-input")
        try click(pathField, "the Go to Folder field")
        let folderPath = parent.hasSuffix("/") ? parent : parent + "/"
        phase("typing-go-to-path")
        pathField.typeKey("a", modifierFlags: .command)
        pathField.typeText(folderPath)
        phase("verifying-go-to-value")
        var observedInput = "no visible path value"
        try wait("enter the exact fixture parent in Go to Folder", detail: { observedInput }) {
            guard pathField.exists, let text = pathField.value as? String else { return false }
            let exact = text == folderPath || text == parent
            observedInput = exact ? "exact path was read" : "a different path value was read"
            return exact
        }
        phase("submitting-go-to-path")
        pathField.typeKey(XCUIKeyboardKey.return, modifierFlags: [])
        phase("looking-for-folder-row")

        // Native macOS picker filename text may expose AXValue instead of
        // AXLabel, and a list item may use an outline row rather than a table.
        // The later app confirmation still independently checks the full path.
        let name = NSPredicate(format: "value == %@ OR label == %@ OR identifier == %@", folder, folder, folder)
        let rows = [picker.staticTexts.matching(name), picker.cells.matching(name),
                    picker.outlineRows.matching(name), picker.tableRows.matching(name)]
        var row: XCUIElement?
        var observedRows: [Int] = []
        try wait("find only the requested source folder", detail: {
            "Hittable exact counts for queried text/cell/outline/table roles: \(observedRows)."
        }) {
            observedRows = []
            for query in rows {
                let candidates = query.allElementsBoundByIndex.filter { $0.exists && $0.isHittable }
                observedRows.append(candidates.count)
                guard candidates.count <= 1 else { return false }
                if let exact = candidates.first { row = exact; return true }
            }
            return false
        }
        phase("clicking-folder-row")
        try XCTUnwrap(row).click()
        phase("choosing-folder")
        try click(choose, pickerAction)
        phase("verifying-canonical-source")

        let path = URL(fileURLWithPath: parent, isDirectory: true)
            .appendingPathComponent(folder, isDirectory: true).resolvingSymlinksInPath().path
        try wait("show the exact chosen source in the confirmation sheet") {
            self.reviewSheet.exists && self.reviewSheet.staticTexts.allElementsBoundByIndex.contains { field in
                [field.value as? String, field.label].compactMap { $0 }
                    .contains { $0.components(separatedBy: "\n").first == path }
            }
        }
    }

    func cancelFromDefault() throws {
        announce("checking-default-cancel")
        let cancel = reviewSheet.buttons.matching(identifier: "Cancel").element
        try wait("offer Cancel before requesting a draft") { self.isUsable(cancel) }
        // Return is deliberately used instead of clicking Cancel: opening the
        // confirmation must not make draft creation the default action.
        announce("pressing-default-cancel")
        app.typeKey(XCUIKeyboardKey.return, modifierFlags: [])
        let intake = window.buttons.matching(identifier: "GuideOpenSource").element
        try wait("return to the unmapped view after default cancellation") {
            !self.reviewSheet.exists && self.isUsable(intake)
        }
    }

    func createOfflineDraft(named folder: String) throws {
        announce("confirming-offline-draft")
        try click(reviewSheet.buttons.matching(identifier: draftAction).element, draftAction)
        announce("waiting-for-host-draft")
        let status = window.staticTexts.matching(identifier: "GuideStatus").element
        let name = NSPredicate(format: "label == %@ OR value == %@", "Feature Map · \(folder)", "Feature Map · \(folder)")
        let project = window.staticTexts.matching(name).element
        try wait("show the requested project and unreviewed local draft", timeout: 65) {
            project.exists && status.exists &&
            self.staticValue(status).contains("First map drafted locally, not yet reviewed.")
        }
        let review = window.buttons.matching(identifier: "GuideTry").element
        XCTAssertFalse(review.exists && review.isEnabled, "Draft creation must not grant a trial scope.")
    }
}

final class FirstMapTests: XCTestCase {
    @MainActor
    func testCancelThenCreateRealOfflineDraft() throws {
        continueAfterFailure = false
        announce("runner-started")
        let file = try XCTUnwrap(Bundle(for: FirstMapTests.self).url(forResource: "fixture", withExtension: "json"))
        let f = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: file))
        let url = URL(fileURLWithPath: f.app, isDirectory: true).resolvingSymlinksInPath()
        let bundle = try XCTUnwrap(Bundle(url: url))
        let id = "org.coevon.desktop"
        XCTAssertEqual(bundle.bundleIdentifier, id)
        XCTAssertTrue(NSRunningApplication.runningApplications(withBundleIdentifier: id).isEmpty,
                      "Close other Coevon preview copies before running this disposable GUI test.")

        let ui = Driver(url)
        ui.app.launchEnvironment = f.environment
        ui.app.launchArguments = []
        announce("launching-exact-preview")
        ui.app.launch()
        announce("preview-launch-returned")
        let running = NSRunningApplication.runningApplications(withBundleIdentifier: id)
        guard running.count == 1, running[0].bundleURL?.resolvingSymlinksInPath().path == url.path else {
            XCTFail("XCTest did not launch the exact staged Coevon preview")
            return
        }
        defer { if ui.app.state != .notRunning { ui.app.terminate() } }
        XCTAssertTrue(ui.app.wait(for: .runningForeground, timeout: 15))
        try ui.wait("wait for the normal native window") { ui.window.exists }

        announce("normal-window-ready")
        try ui.chooseSource(parent: f.sourceParent, folder: f.cancel, flow: .cancel)
        try ui.cancelFromDefault()
        announce("default-cancel-observed")
        try ui.chooseSource(parent: f.sourceParent, folder: f.confirmed, flow: .confirm)
        try ui.createOfflineDraft(named: f.confirmed)
        // The preview does not install a Quit menu item. Tear down the exact
        // fixture process only after proving the result in its native window.
        announce("terminating-exact-fixture-app")
        ui.app.terminate()
        XCTAssertTrue(ui.app.wait(for: .notRunning, timeout: 15))
        announce("fixture-app-stopped")
    }
}
