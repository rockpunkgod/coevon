import AppKit
import XCTest

// A separate native UI test runner. Use exactly the staged application, its
// normal launch, and the same controls as an operator. Do not send host RPC.
private struct Fixture: Decodable {
    let app, sourceParent, cancel, escape, confirmed: String
    let environment: [String: String]
}

private enum SourceFlow: String { case cancel, escape, confirm }

private enum CancellationKey: String {
    case plainReturn = "default-cancel"
    case plainEscape = "escape-cancel"

    var key: XCUIKeyboardKey {
        switch self {
        case .plainReturn: return .return
        case .plainEscape: return .escape
        }
    }

    var label: String { self == .plainReturn ? "Return" : "Escape" }
}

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

    private let observePickerInput: Bool

    init(_ url: URL, observePickerInput: Bool) {
        app = XCUIApplication(url: url)
        self.observePickerInput = observePickerInput
    }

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

    private func pickerInputDetail(_ text: String, path: String,
                                   withSlash: String, folder: String) -> String {
        let withoutTrailingSlash = text.hasSuffix("/") ? String(text.dropLast()) : text
        let privateAlias = path.hasPrefix("/private/") ? String(path.dropFirst("/private".count)) : "/private" + path
        let category: String
        if text.isEmpty {
            category = "empty"
        } else if withoutTrailingSlash == privateAlias {
            category = "alternate system path spelling (not accepted)"
        } else if path.hasPrefix(text) {
            category = "proper prefix of expected input"
        } else if text.hasSuffix(path) || text.hasSuffix(withSlash) {
            category = "exact target preceded by extra text"
        } else if text.hasPrefix(path) {
            category = "exact target followed by extra text"
        } else if withoutTrailingSlash.split(separator: "/").last == Substring(folder) {
            category = "expected final folder with a different preceding path"
        } else {
            category = "different path"
        }
        // The old field could have a system-suggested folder. Do not print it.
        return "Go to Folder readback: \(category); \(text.utf8.count) bytes read, \(withSlash.utf8.count) expected with trailing slash."
    }

    func chooseSource(parent: String, folder: String, flow: SourceFlow) throws {
        func phase(_ name: String) { announce("\(flow.rawValue)-\(name)") }
        let path = URL(fileURLWithPath: parent, isDirectory: true)
            .appendingPathComponent(folder, isDirectory: true).resolvingSymlinksInPath().path
        phase("opening-picker")
        let intake = window.buttons.matching(identifier: "GuideOpenSource").element
        try click(intake, "Open Source Folder")
        let picker = window.sheets.containing(.button, identifier: pickerAction).element
        let choose = picker.buttons.matching(identifier: pickerAction).element
        // Both runner architectures expose the native Go to Folder editor
        // as PathTextField. Restrict checks to its actual modal presentations.
        let pathEditor = NSPredicate(format: "identifier == %@", "PathTextField")
        let modalEditors = [
            window.sheets.textFields.matching(pathEditor).firstMatch,
            window.popovers.textFields.matching(pathEditor).firstMatch,
        ]
        try wait("show the native folder picker without Go to Folder") {
            picker.exists && choose.exists && modalEditors.allSatisfy { !$0.exists }
        }
        phase("picker-visible")

        phase("sending-go-to-shortcut")
        app.typeKey("g", modifierFlags: [.command, .shift])
        phase("looking-for-go-to-input")
        // Require the unique exact editor in this window before typing or
        // clicking. firstMatch above is only used to check presence/absence.
        let pathField = window.textFields.matching(pathEditor).element
        try wait("find the native Go to Folder field") {
            modalEditors.contains { $0.exists } && self.isUsable(pathField)
        }
        phase("clicking-go-to-input")
        try click(pathField, "the Go to Folder field")
        // Navigate directly to the existing fixture directory. The content
        // row in its parent is not a stable accessibility target in NSOpenPanel.
        let folderPath = path.hasSuffix("/") ? path : path + "/"
        phase("typing-go-to-path")
        switch flow {
        case .cancel:
            pathField.typeKey("a", modifierFlags: .command)
        case .escape, .confirm:
            // A reopened native editor may still contain the last path. Select
            // its whole line from a known caret position, then replace it once.
            pathField.typeKey(XCUIKeyboardKey.leftArrow, modifierFlags: .command)
            pathField.typeKey(XCUIKeyboardKey.rightArrow, modifierFlags: [.command, .shift])
        }
        pathField.typeText(folderPath)
        phase("verifying-go-to-value")
        var observedInput = "no visible path value"
        try wait("enter the exact fixture directory in Go to Folder", detail: { observedInput }) {
            guard pathField.exists, let text = pathField.value as? String else { return false }
            let exact = text == folderPath || text == path
            if exact {
                observedInput = "exact path was read"
            } else if self.observePickerInput {
                observedInput = self.pickerInputDetail(text, path: path, withSlash: folderPath, folder: folder)
            } else {
                observedInput = "a different path value was read"
            }
            return exact
        }
        phase("submitting-go-to-path")
        pathField.typeKey(XCUIKeyboardKey.return, modifierFlags: [])
        phase("waiting-for-go-to-dismissal")
        // Probe only the editor, not the file chooser's directory entries.
        // Being disabled or covered is not the same as being dismissed.
        try wait("dismiss the submitted Go to Folder editor") {
            modalEditors.allSatisfy { !$0.exists }
        }
        phase("choosing-folder")
        try click(choose, pickerAction)
        phase("verifying-canonical-source")

        try wait("show the exact chosen source in the confirmation sheet") {
            self.reviewSheet.exists && self.reviewSheet.staticTexts.allElementsBoundByIndex.contains { field in
                [field.value as? String, field.label].compactMap { $0 }
                    .contains { $0.components(separatedBy: "\n").first == path }
            }
        }
    }

    func cancelUsing(_ shortcut: CancellationKey) throws {
        let stage = shortcut.rawValue
        let keyName = shortcut.label
        announce("checking-\(stage)")
        let sheet = reviewSheet
        let cancel = sheet.buttons.matching(identifier: "Cancel").element
        var foreground = false
        try wait("offer Cancel in the foreground before requesting a draft", detail: {
            "Staged application was foreground: \(foreground)."
        }) {
            foreground = self.app.state == .runningForeground
            return foreground && self.isUsable(cancel)
        }
        // Send the selected plain key once to this exact sheet. Do not focus
        // or click Cancel, retry a key, or substitute another shortcut.
        announce("pressing-\(stage)")
        sheet.typeKey(shortcut.key, modifierFlags: [])
        // A returned XCTest call is not proof that the sheet handled it.
        announce("\(stage)-sheet-\(keyName.lowercased())-dispatched")
        let intake = window.buttons.matching(identifier: "GuideOpenSource").element
        var sawDismissal = false
        var observed = "No confirmation state was observed after \(keyName)."
        // Check both actual dismissal and recovery of the unmapped intake.
        try wait("return to the unmapped view after plain \(keyName) cancellation", detail: { observed }) {
            guard !sheet.exists else {
                observed = "First-map confirmation is still present after \(keyName)."
                return false
            }
            if !sawDismissal {
                sawDismissal = true
                announce("\(stage)-sheet-dismissed")
            }
            let present = intake.exists
            let enabled = present && intake.isEnabled
            let hittable = enabled && intake.isHittable
            observed = "Confirmation dismissed; Open Source Folder present=\(present), enabled=\(enabled), hittable=\(hittable)."
            return hittable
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
        let parent = URL(fileURLWithPath: f.sourceParent, isDirectory: true).resolvingSymlinksInPath()
        let sources = [f.cancel, f.escape, f.confirmed].map { name -> String in
            let path = parent.appendingPathComponent(name, isDirectory: true).resolvingSymlinksInPath()
            XCTAssertEqual(path.deletingLastPathComponent().path, parent.path,
                           "Source must be a direct child of the disposable fixture.")
            return path.path
        }
        XCTAssertEqual(Set(sources).count, 3, "Return, Escape and Create require separate source controls.")
        let url = URL(fileURLWithPath: f.app, isDirectory: true).resolvingSymlinksInPath()
        let bundle = try XCTUnwrap(Bundle(url: url))
        let id = "org.coevon.desktop"
        XCTAssertEqual(bundle.bundleIdentifier, id)
        XCTAssertTrue(NSRunningApplication.runningApplications(withBundleIdentifier: id).isEmpty,
                      "Close other Coevon preview copies before running this disposable GUI test.")

        let ui = Driver(url, observePickerInput: f.environment["COEVON_MAC_FIRST_MAP_SHEET_PROBE"] == "1")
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
        try ui.cancelUsing(.plainReturn)
        announce("default-cancel-observed")

        // Reopen through the real native source picker. A different exact
        // path makes Escape independent of the already-dismissed Return alert.
        try ui.chooseSource(parent: f.sourceParent, folder: f.escape, flow: .escape)
        try ui.cancelUsing(.plainEscape)
        announce("escape-cancel-observed")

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
