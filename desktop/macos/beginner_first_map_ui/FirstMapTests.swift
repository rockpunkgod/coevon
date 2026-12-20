import AppKit
import XCTest

// A separate native UI test runner. Use exactly the staged application, its
// normal launch, and the same controls as an operator. Do not send host RPC.
private struct Fixture: Decodable {
    let app, sourceParent, cancel, confirmed: String
    let environment: [String: String]
}

@MainActor
private final class Driver {
    let app: XCUIApplication
    private let windowTitle = "Coevon · Feature Map — macOS Preview"
    private let pickerAction = "Choose Source Folder"
    private let draftAction = "Create Offline Draft"

    init(_ url: URL) { app = XCUIApplication(url: url) }

    var window: XCUIElement { app.windows.matching(identifier: windowTitle).element }

    private func isUsable(_ control: XCUIElement) -> Bool {
        control.exists && control.isEnabled && control.isHittable
    }

    private func staticValue(_ control: XCUIElement) -> String {
        [control.value as? String, control.label].compactMap { $0 }.joined(separator: "\n")
    }

    func wait(_ activity: String, timeout: TimeInterval = 22, detail: (() -> String)? = nil, until: () -> Bool) throws {
        let end = ProcessInfo.processInfo.systemUptime + timeout
        repeat {
            if until() { return }
            RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.14))
        } while ProcessInfo.processInfo.systemUptime < end
        let observed = detail?() ?? (window.exists ? String(window.debugDescription.prefix(1600)) : "(no expected window)")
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

    func chooseSource(parent: String, folder: String) throws {
        let intake = window.buttons.matching(identifier: "GuideOpenSource").element
        try click(intake, "Open Source Folder")
        let picker = window.sheets.containing(.button, identifier: pickerAction).element
        let choose = picker.buttons.matching(identifier: pickerAction).element
        try wait("show the native folder picker") { picker.exists && choose.exists }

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
        func newEditors() -> [[XCUIElement]] {
            pathFields.map { query in
                query.allElementsBoundByIndex.filter { self.isUsable($0) && !existing.contains(identity($0)) }
            }
        }

        app.typeKey("g", modifierFlags: [.command, .shift])
        var navigationField: XCUIElement?
        try wait("find the new native Go to Folder field", detail: {
            "Open panel visible: \(picker.exists); new sheet/popover text/search/combo counts: \(newEditors().map(\.count))."
        }) {
            // A nested sheet may also appear in an ancestor query. Count one
            // logical editor once in each role, and never choose an ambiguous
            // match. Text fields take precedence over composite inputs.
            let groups = newEditors()
            for role in 0..<3 {
                let matches = groups[role] + groups[role + 3]
                let unique = Dictionary(grouping: matches) { "\(identity($0)):\($0.frame)" }
                guard unique.count <= 1 else { return false }
                if let only = unique.values.first?.first { navigationField = only; return true }
            }
            return false
        }
        let pathField = try XCTUnwrap(navigationField)
        try click(pathField, "the Go to Folder field")
        let folderPath = parent.hasSuffix("/") ? parent : parent + "/"
        pathField.typeKey("a", modifierFlags: .command)
        pathField.typeText(folderPath)
        try wait("enter the exact fixture parent in Go to Folder", detail: {
            "Path input exists: \(pathField.exists); new modal editor counts: \(newEditors().map(\.count))."
        }) {
            guard pathField.exists, let text = pathField.value as? String else { return false }
            return text == folderPath || text == parent
        }
        pathField.typeKey(XCUIKeyboardKey.return, modifierFlags: [])

        // Native macOS picker filename text may expose AXValue instead of
        // AXLabel, and a list item may use an outline row rather than a table.
        // The later app confirmation still independently checks the full path.
        let name = NSPredicate(format: "value == %@ OR label == %@ OR identifier == %@", folder, folder, folder)
        let rows = [picker.staticTexts.matching(name), picker.cells.matching(name),
                    picker.outlineRows.matching(name), picker.tableRows.matching(name)]
        var row: XCUIElement?
        let parentName = URL(fileURLWithPath: parent, isDirectory: true).lastPathComponent
        try wait("find only the requested source folder", detail: {
            let locations = picker.popUpButtons.allElementsBoundByIndex + picker.buttons.allElementsBoundByIndex
            let showsParent = locations.contains { $0.value as? String == parentName || $0.label == parentName }
            let counts = rows.map(\.count)
            let hits = rows.map { $0.allElementsBoundByIndex.filter { $0.exists && $0.isHittable }.count }
            return "Fixture parent is named in picker controls: \(showsParent); new modal editor counts: \(newEditors().map(\.count)); exact text/cell/outline/table matches: \(counts), hittable \(hits)."
        }) {
            for query in rows {
                let candidates = query.allElementsBoundByIndex.filter { $0.exists && $0.isHittable }
                guard candidates.count <= 1 else { return false }
                if let exact = candidates.first { row = exact; return true }
            }
            return false
        }
        try XCTUnwrap(row).click()
        try click(choose, pickerAction)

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
        let cancel = reviewSheet.buttons.matching(identifier: "Cancel").element
        try wait("offer Cancel before requesting a draft") { self.isUsable(cancel) }
        // Return is deliberately used instead of clicking Cancel: opening the
        // confirmation must not make draft creation the default action.
        app.typeKey(XCUIKeyboardKey.return, modifierFlags: [])
        let intake = window.buttons.matching(identifier: "GuideOpenSource").element
        try wait("return to the unmapped view after default cancellation") {
            !self.reviewSheet.exists && self.isUsable(intake)
        }
    }

    func createOfflineDraft(named folder: String) throws {
        try click(reviewSheet.buttons.matching(identifier: draftAction).element, draftAction)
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
        ui.app.launch()
        let running = NSRunningApplication.runningApplications(withBundleIdentifier: id)
        guard running.count == 1, running[0].bundleURL?.resolvingSymlinksInPath().path == url.path else {
            XCTFail("XCTest did not launch the exact staged Coevon preview")
            return
        }
        defer { if ui.app.state != .notRunning { ui.app.terminate() } }
        XCTAssertTrue(ui.app.wait(for: .runningForeground, timeout: 15))
        try ui.wait("wait for the normal native window") { ui.window.exists }

        try ui.chooseSource(parent: f.sourceParent, folder: f.cancel)
        try ui.cancelFromDefault()
        try ui.chooseSource(parent: f.sourceParent, folder: f.confirmed)
        try ui.createOfflineDraft(named: f.confirmed)
        // The preview does not install a Quit menu item. Tear down the exact
        // fixture process only after proving the result in its native window.
        ui.app.terminate()
        XCTAssertTrue(ui.app.wait(for: .notRunning, timeout: 15))
    }
}
