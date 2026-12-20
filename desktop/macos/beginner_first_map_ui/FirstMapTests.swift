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

    func wait(_ activity: String, timeout: TimeInterval = 22, until: () -> Bool) throws {
        let end = ProcessInfo.processInfo.systemUptime + timeout
        repeat {
            if until() { return }
            RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.14))
        } while ProcessInfo.processInfo.systemUptime < end
        let detail = window.exists ? String(window.debugDescription.prefix(6000)) : "(no expected window)"
        throw NSError(domain: "CoevonFirstMapUI", code: 1, userInfo: [
            NSLocalizedDescriptionKey: "Timed out trying to \(activity).\n\(detail)"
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

        // Navigate to the isolated parent through the normal macOS Go to Folder
        // keyboard shortcut, then choose a unique folder by its visible name.
        // The exact canonical path is checked again in the confirmation sheet
        // before any action can ask the real Host to create a draft.
        app.typeKey("g", modifierFlags: [.command, .shift])
        app.typeKey("a", modifierFlags: .command)
        app.typeText(parent)
        app.typeKey(XCUIKeyboardKey.return, modifierFlags: [])

        let name = NSPredicate(format: "label == %@ OR identifier == %@", folder, folder)
        let rows = [picker.staticTexts.matching(name), picker.cells.matching(name),
                    picker.tableRows.matching(name)]
        var row: XCUIElement?
        try wait("find only the requested source folder") {
            row = rows.lazy.compactMap { query -> XCUIElement? in
                let candidates = query.allElementsBoundByIndex.filter { $0.exists && $0.isHittable }
                return candidates.count == 1 ? candidates[0] : nil
            }.first
            return row != nil
        }
        try XCTUnwrap(row).click()
        try click(choose, pickerAction)

        let path = URL(fileURLWithPath: parent, isDirectory: true)
            .appendingPathComponent(folder, isDirectory: true).resolvingSymlinksInPath().path
        try wait("show the exact chosen source in the confirmation sheet") {
            self.reviewSheet.exists && self.reviewSheet.staticTexts.allElementsBoundByIndex
                .contains { self.staticValue($0).contains(path) }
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
