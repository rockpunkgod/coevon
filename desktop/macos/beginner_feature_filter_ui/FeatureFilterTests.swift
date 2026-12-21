import AppKit
import XCTest

private struct FilterFixture: Decodable {
    let app, project, map: String
    let environment: [String: String]
}

@MainActor
private final class FilterUI {
    let app: XCUIApplication
    init(_ app: XCUIApplication) { self.app = app }
    private var window: XCUIElement {
        app.windows.matching(identifier: "Coevon · Feature Map — macOS Preview").element
    }
    private func control(_ id: String) -> XCUIElement {
        // NSSearchField's search-icon button shares its identifier on macOS.
        // Match the actual AppKit widget class, never an arbitrary first match.
        let query: XCUIElementQuery
        switch id {
        case "GuideSearch": query = window.searchFields
        case "GuideGoal": query = window.textFields
        case "GuideInspector": query = window.textViews
        case "GuideInspectorTitle", "GuideCoverage": query = window.staticTexts
        default: preconditionFailure("Unknown feature filter control: " + id)
        }
        return query.matching(identifier: id).element
    }
    private func button(_ id: String) -> XCUIElement { window.buttons.matching(identifier: id).element }
    private func grant(_ id: String) -> XCUIElement { button("GuideSelect-file:" + id) }
    private func text(_ id: String) -> String {
        let item = control(id)
        guard item.exists else { return "" }
        return [item.value as? String, item.label].compactMap { $0 }.joined(separator: "\n")
    }
    private func titleIs(_ expected: String) -> Bool {
        text("GuideInspectorTitle").components(separatedBy: "\n").contains(expected)
    }
    private func grantStatus(_ item: XCUIElement, _ expected: String) -> Bool {
        usable(item) && (item.title == expected || item.label.hasSuffix(": " + expected))
    }
    private func usable(_ item: XCUIElement) -> Bool { item.exists && item.isEnabled && item.isHittable }
    private func wait(_ step: String, _ until: () -> Bool) throws {
        let end = ProcessInfo.processInfo.systemUptime + 20
        while ProcessInfo.processInfo.systemUptime < end {
            if until() { return }
            RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.1))
        }
        throw NSError(domain: "CoevonFeatureFilterUI", code: 1,
                      userInfo: [NSLocalizedDescriptionKey: "Did not observe: " + step])
    }

    private func click(_ item: XCUIElement, _ name: String) throws {
        try wait(name) { self.usable(item) }
        item.click()
    }
    private func filter(_ query: String, count: Int) throws {
        let search = control("GuideSearch")
        try click(search, "the editable feature search")
        // Select this one-line editor without depending on a separate Edit menu.
        search.typeKey(XCUIKeyboardKey.leftArrow, modifierFlags: .command)
        search.typeKey(XCUIKeyboardKey.rightArrow, modifierFlags: [.command, .shift])
        if query.isEmpty { search.typeKey(XCUIKeyboardKey.delete, modifierFlags: []) }
        else { search.typeText(query) }
        let wanted = "\(count) of 5 features · "
        try wait("native field and matching result count for \(query)") {
            (search.value as? String ?? "") == query &&
                self.text("GuideCoverage").components(separatedBy: "\n").contains(where: { $0.hasPrefix(wanted) })
        }
    }
    private func emptyInspector(_ title: String) -> Bool {
        titleIs(title) && !button("GuidePin").exists && !button("GuideCopyDraft").exists
    }

    func exercise() throws {
        let orders = "api/orders.py", refunds = "api/refunds.py", help = "app/help/page.tsx"
        let goalText = "Keep one order confirmation"
        try wait("the bound shop feature map") {
            self.text("GuideCoverage").components(separatedBy: "\n").contains(where: { $0.hasPrefix("5 of 5 features · ") })
        }
        try filter("orders.py", count: 1)
        let permission = grant(orders)
        try wait("the visibly locked order card") { self.grantStatus(permission, "Locked") }
        permission.click()
        let goal = control("GuideGoal")
        try click(goal, "the editable expected effect")
        goal.typeText(goalText)
        try click(button("GuideExplain"), "the explanation tab")
        try wait("the specific local draft and its copy action") {
            self.usable(self.button("GuideCopyDraft")) && self.text("GuideInspector").contains("src/api/orders.py")
        }

        // Filtering to the same card retains inspection. Filtering to a *different*
        // visible card must not silently retarget to that card, or stay on the hidden one.
        try filter("file:api/orders.py", count: 1)
        try wait("the same focused draft") { self.usable(self.button("GuideCopyDraft")) }
        try filter("refunds.py", count: 1)
        try wait("refunds visible, orders absent, no focused draft") {
            self.usable(self.grant(refunds)) && !self.grant(orders).exists &&
                self.emptyInspector("Inspect a feature")
        }
        try filter("", count: 5)
        try wait("clearing the filter without resurrecting the old focus") { self.emptyInspector("Inspect a feature") }

        // Select the evidence-only card's row (not its disabled grant); never invoke Add to Map.
        try filter("src/app/help/page.tsx", count: 1)
        let table = window.tables.matching(identifier: "GuideCards").element
        let helpID = "GuideSelect-file:" + help
        let grants = table.buttons.matching(identifier: helpID)
        try wait("one disabled Help permission in the single result") {
            guard grants.count == 1 else { return false }
            let offer = grants.element
            return !offer.isEnabled && (offer.title == "Read only" || offer.label.hasSuffix(": Read only"))
        }
        let rows = table.tableRows.containing(.button, identifier: helpID)
        let label = grants.element.label, suffix = ": Read only"
        let title = label.hasSuffix(suffix) ? String(label.dropLast(suffix.count)) : ""
        let labels = table.staticTexts.matching(NSPredicate(format: "label == %@ OR value == %@", title, title))
        var activation: XCUIElement?
        try wait("an exact hittable Help row or its bound title, not the disabled button") {
            // Rows/text need not expose AXEnabled. Prefer the uniquely bound row;
            // otherwise use only the exact visible title of this same offer.
            let n = rows.count
            guard n <= 1 else { return false }
            if n == 1 && rows.element.isHittable { activation = rows.element; return true }
            if !title.isEmpty && labels.count == 1 && labels.element.isHittable {
                activation = labels.element
                return true
            }
            return false
        }
        try XCTUnwrap(activation).click()
        try click(button("GuideEvidence"), "the evidence tab")
        try wait("the help file and its Add to Map action") {
            self.text("GuideInspector").contains("src/app/help/page.tsx") && self.usable(self.button("GuidePin"))
        }
        try filter("absent-filter-81c2", count: 0)
        try wait("a useful no-matches state without the hidden card's mutation action") {
            self.emptyInspector("No matching features")
        }
        try filter("", count: 5)
        try wait("no view-only action after clearing the search") { self.emptyInspector("Inspect a feature") }

        try click(button("GuidePlan"), "the change plan")
        try wait("the exact original allowed file, goal, and still-locked unrelated card") {
            let lines = self.text("GuideInspector").components(separatedBy: "\n")
            let ordersGrant = self.grant(orders), refundsGrant = self.grant(refunds)
            return self.titleIs("Change Plan") && (goal.value as? String) == goalText &&
                self.grantStatus(ordersGrant, "Allowed") && self.grantStatus(refundsGrant, "Locked") &&
                zip(lines, lines.dropFirst()).contains(where: { $0.0 == "Allowed files (1)" && $0.1 == "  src/api/orders.py" })
        }
    }
}

final class FeatureFilterTests: XCTestCase {
    @MainActor
    func testFilteringDoesNotRetargetInspectionOrChangeGrants() throws {
        continueAfterFailure = false
        let data = try XCTUnwrap(Bundle(for: FeatureFilterTests.self).url(forResource: "fixture", withExtension: "json"))
        let f = try JSONDecoder().decode(FilterFixture.self, from: Data(contentsOf: data))
        let staged = URL(fileURLWithPath: f.app, isDirectory: true).resolvingSymlinksInPath()
        let bundleID = "org.coevon.desktop"
        XCTAssertEqual(Bundle(url: staged)?.bundleIdentifier, bundleID)
        XCTAssertTrue(NSRunningApplication.runningApplications(withBundleIdentifier: bundleID).isEmpty)
        let app = XCUIApplication(url: staged)
        app.launchArguments = ["--repo", f.project, "--map", f.map]
        app.launchEnvironment = f.environment
        app.launch()
        defer { if app.state != .notRunning { app.terminate() } }
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 15))
        let running = NSRunningApplication.runningApplications(withBundleIdentifier: bundleID)
        XCTAssertEqual(running.count, 1)
        XCTAssertEqual(try XCTUnwrap(running.first?.bundleURL).resolvingSymlinksInPath().path, staged.path)
        try FilterUI(app).exercise()
        app.terminate()
        XCTAssertTrue(app.wait(for: .notRunning, timeout: 15))
    }
}
