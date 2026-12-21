import AppKit
import Foundation
import Darwin

/// Native diagnostic window. Decisions are deliberately left to the shared coevon-host.
private final class Host: @unchecked Sendable {
    static let replyTimeout = "Coevon host did not answer in time."
    private let process = Process()
    private let input = Pipe()
    private let output = Pipe()
    private let queue = DispatchQueue(label: "coevon.desktop.host.lines")
    private var ready = false
    private var closed = false
    private var sequence = 0
    private var incoming = Data()
    private struct Pending {
        let completion: (@Sendable (String?) -> Void)?
    }
    private var pending: [Int: Pending] = [:]
    private let onState: @Sendable (Data) -> Void
    private let onError: @Sendable (String) -> Void

    init(url: URL, onState: @escaping @Sendable (Data) -> Void,
         onError: @escaping @Sendable (String) -> Void) throws {
        self.onState = onState
        self.onError = onError
        // Let a failed pipe write throw instead of killing the AppKit process if the host exits.
        _ = fcntl(input.fileHandleForWriting.fileDescriptor, F_SETNOSIGPIPE, 1)
        process.executableURL = url
        process.standardInput = input
        process.standardOutput = output
        process.terminationHandler = { [weak self] _ in
            guard let self else { return }
            self.queue.async { [self] in self.fail("Coevon host disconnected.") }
        }
        try process.run()
        output.fileHandleForReading.readabilityHandler = { [weak self] handle in
            let chunk = handle.availableData
            if chunk.isEmpty { handle.readabilityHandler = nil }
            guard let self else { return }
            self.queue.async { [self] in
                if chunk.isEmpty { self.fail("Coevon host disconnected.") }
                else { self.consume(chunk) }
            }
        }
        queue.asyncAfter(deadline: .now() + .seconds(8)) { [weak self] in
            guard let self, !self.ready else { return }
            self.fail("Coevon host did not finish the handshake.")
        }
    }

    private func consume(_ chunk: Data) {
        guard !closed else { return }
        incoming.append(chunk)
        while let newline = incoming.firstIndex(of: 10) {
            let line = Data(incoming[..<newline])
            incoming.removeSubrange(...newline)
            guard let value = try? JSONSerialization.jsonObject(with: line) as? [String: Any] else {
                return fail("Malformed host response.")
            }
            if value["event"] as? String == "ready" {
                guard !ready, value["protocol"] as? Int == 1 else {
                    return fail("Unsupported host protocol.")
                }
                ready = true
            } else if !ready {
                return fail("Host did not negotiate a protocol.")
            }
            if let id = value["id"] as? Int {
                guard let request = pending.removeValue(forKey: id) else { continue }
                // State already precedes its reply. Preserve that order on the main queue.
                onState(line)
                request.completion?(value["error"] as? String)
            } else {
                onState(line)
            }
        }
    }

    func send(_ method: String, parameters: [String: Any] = [:],
              completion: (@Sendable (String?) -> Void)? = nil) {
        guard let encoded = try? JSONSerialization.data(withJSONObject: parameters) else {
            let reason = "Could not encode request to Coevon host."
            completion?(reason)
            onError(reason)
            return
        }
        queue.async { [self] in
            guard ready, !closed else {
                completion?("Coevon host is not connected.")
                return
            }
            sequence += 1
            let id = sequence
            do {
                let params = try JSONSerialization.jsonObject(with: encoded)
                var line = try JSONSerialization.data(withJSONObject: [
                    "id": id, "method": method, "params": params,
                ])
                line.append(10)
                pending[id] = Pending(completion: completion)
                try input.fileHandleForWriting.write(contentsOf: line)
                queue.asyncAfter(deadline: .now() + .seconds(90)) { [weak self] in
                    guard let self, let request = self.pending.removeValue(forKey: id) else { return }
                    let reason = Self.replyTimeout
                    request.completion?(reason)
                    self.onError(reason)
                }
            } catch {
                fail("Could not send request to Coevon host.")
            }
        }
    }

    private func fail(_ reason: String) {
        guard !closed else { return }
        let requests = Array(pending.values)
        shutdown()
        onError(reason)
        for request in requests { request.completion?(reason) }
    }

    private func shutdown() {
        closed = true
        pending.removeAll()
        output.fileHandleForReading.readabilityHandler = nil
        try? input.fileHandleForWriting.close()
    }

    func close() { queue.sync { if !closed { shutdown() } } }
}

/// Keep confirmation disarmed until the user has provided a decision. The
/// completion independently rechecks this gate and the exact host-bound form.
@MainActor
private final class ConfirmationInputGate: NSObject, NSTextFieldDelegate {
    private let note: NSTextField
    private let external: NSButton?
    private let apply: NSButton

    init(note: NSTextField, external: NSButton?, apply: NSButton) {
        self.note = note
        self.external = external
        self.apply = apply
        super.init()
        note.delegate = self
        external?.target = self
        external?.action = #selector(update)
        update()
    }

    var isReady: Bool {
        !note.stringValue.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            && (external == nil || external?.state == .on)
    }

    @objc private func update() { apply.isEnabled = isReady }
    func controlTextDidChange(_ notification: Notification) { update() }
}

/// Keep an incomplete manual review in its sheet. Only inputs affect these
/// buttons; the completion and host still recheck the bound worktree evidence.
@MainActor
private final class ManualReviewInputGate: NSObject, NSTextFieldDelegate {
    static let verdicts = ["passed", "failed", "not_applicable", "unverifiable"]
    typealias Item = (key: String, choice: NSPopUpButton, basis: NSTextField)

    struct Decision {
        let reason: String
        let items: [[String: String]]
        var canPass: Bool { !items.contains { $0["verdict"] == "failed" } }
    }

    private let checked: NSButton
    private let reason: NSTextField
    private let items: [Item]
    private let hint: NSTextField
    private let back: NSButton
    private let pass: NSButton

    init(checked: NSButton, reason: NSTextField, items: [Item],
         hint: NSTextField, back: NSButton, pass: NSButton) {
        self.checked = checked
        self.reason = reason
        self.items = items
        self.hint = hint
        self.back = back
        self.pass = pass
        super.init()
        checked.target = self
        checked.action = #selector(update)
        observe(reason)
        for item in items {
            item.choice.target = self
            item.choice.action = #selector(update)
            observe(item.basis)
        }
        update()
    }

    private func observe(_ field: NSTextField) {
        field.delegate = self
        // Return finishes editing; it must not fall through to a sheet button.
        field.target = self
        field.action = #selector(update)
    }

    private func written(_ field: NSTextField, live: Bool) -> String {
        let text = live ? (field.currentEditor()?.string ?? field.stringValue) : field.stringValue
        return text.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private func evaluate(live: Bool) -> (decision: Decision?, hint: String) {
        guard checked.state == .on else { return (nil, "Confirm that you reviewed these exact changes.") }
        let why = written(reason, live: live)
        guard !why.isEmpty else { return (nil, "Enter an overall review reason.") }
        var verdicts: [[String: String]] = []
        for item in items {
            let index = item.choice.indexOfSelectedItem - 1
            let basis = written(item.basis, live: live)
            guard Self.verdicts.indices.contains(index), !basis.isEmpty else {
                return (nil, "Choose a verdict and enter a reason for every item.")
            }
            verdicts.append(["key": item.key, "verdict": Self.verdicts[index], "reason": basis])
        }
        let decision = Decision(reason: why, items: verdicts)
        return (decision, decision.canPass
                ? "Choose Pass stage or Send back."
                : "A failed item can only be sent back.")
    }

    func submission(passed: Bool) -> Decision? {
        // Field-editor text is only a live hint. Submit the committed values.
        guard let decision = evaluate(live: false).decision, !passed || decision.canPass else { return nil }
        return decision
    }

    @objc private func update() {
        let state = evaluate(live: true)
        back.isEnabled = state.decision != nil
        pass.isEnabled = state.decision?.canPass == true
        hint.stringValue = state.hint
    }

    func controlTextDidChange(_ notification: Notification) { update() }
    func controlTextDidEndEditing(_ notification: Notification) { update() }
}

/// NSScrollView scrolls the document's frame, not the fitting size of rows
/// constrained inside an otherwise zero-sized NSView. Keep a real, flipped
/// document and measure wrapping evidence at the actual clipped width.
@MainActor
private final class ReviewFormDocument: NSView {
    private let rows: [NSControl]
    private var measuredViewport: NSSize?
    override var isFlipped: Bool { true }

    init(rows: [NSControl], size: NSSize) {
        self.rows = rows
        super.init(frame: NSRect(origin: .zero, size: size))
        autoresizesSubviews = false
        for row in rows { addSubview(row) }
    }

    required init?(coder: NSCoder) { fatalError("Review forms are created programmatically") }

    func fit(in viewport: NSSize) {
        let inset: CGFloat = 8
        let width = viewport.width - 2 * inset
        guard width > 0, viewport.height > 0, measuredViewport != viewport else { return }
        measuredViewport = viewport // Setting the document frame can re-tile the scroll view.
        var y = inset
        for row in rows {
            var rowWidth = width
            var height = max(24, ceil(row.intrinsicContentSize.height))
            if let label = row as? NSTextField, !label.isEditable {
                label.preferredMaxLayoutWidth = width
                let available = NSRect(x: 0, y: 0, width: width, height: CGFloat.greatestFiniteMagnitude)
                height = max(18, ceil(label.cell?.cellSize(forBounds: available).height ?? 0),
                             ceil(label.intrinsicContentSize.height))
            } else if let button = row as? NSButton {
                // Keep checkbox/popup hit targets around their native indicator and title.
                rowWidth = min(width, max(44, ceil(button.intrinsicContentSize.width)))
            }
            row.frame = NSRect(x: inset, y: y, width: rowWidth, height: height)
            y += height + inset
        }
        setFrameSize(NSSize(width: viewport.width, height: max(viewport.height, y)))
    }
}

@MainActor
private final class ReviewFormScrollView: NSScrollView {
    init(rows: [NSControl], size: NSSize) {
        super.init(frame: NSRect(origin: .zero, size: size))
        hasVerticalScroller = true
        documentView = ReviewFormDocument(rows: rows, size: size)
        tile()
        contentView.scroll(to: .zero)
        reflectScrolledClipView(contentView)
    }

    required init?(coder: NSCoder) { fatalError("Review forms are created programmatically") }

    override func tile() {
        super.tile()
        (documentView as? ReviewFormDocument)?.fit(in: contentSize)
    }
}

/// A native divider with manually sized panes. The outer window uses Auto
/// Layout, but no constraints size the two scroll views inside this split.
@MainActor
private final class WorktreeSplitView: NSSplitView, NSSplitViewDelegate {
    private static let initialListWidth: CGFloat = 330
    private static let minimumListWidth: CGFloat = 280
    private static let minimumEvidenceWidth: CGFloat = 320
    private let worktrees: NSScrollView
    private let evidence: NSScrollView

    init(size: NSSize, worktrees: NSScrollView, evidence: NSScrollView) {
        self.worktrees = worktrees
        self.evidence = evidence
        super.init(frame: NSRect(origin: .zero, size: size))
        isVertical = true
        dividerStyle = .thin
        // Give both real child views their initial frames before AppKit can
        // arrange them; attaching a zero-width pane can mark it as collapsed.
        placePanes(preferredListWidth: Self.initialListWidth)
        addArrangedSubview(worktrees)
        addArrangedSubview(evidence)
        delegate = self
        placePanes(preferredListWidth: Self.initialListWidth)
    }

    required init?(coder: NSCoder) { fatalError("Worktree split is created programmatically") }

    private var availableWidth: CGFloat { max(0, bounds.width - dividerThickness) }

    private var listWidthRange: ClosedRange<CGFloat> {
        let maximum = availableWidth - Self.minimumEvidenceWidth
        if maximum >= Self.minimumListWidth { return Self.minimumListWidth...maximum }
        // An intermediate bounds change can come in before the window applies
        // its minimum size. Keep both panes proportional in that case.
        let share = Self.minimumListWidth / (Self.minimumListWidth + Self.minimumEvidenceWidth)
        let interim = availableWidth * share
        return interim...interim
    }

    private func placePanes(preferredListWidth: CGFloat) {
        guard availableWidth > 0, bounds.height > 0 else { return }
        let range = listWidthRange
        let width = min(max(preferredListWidth, range.lowerBound), range.upperBound)
        let listFrame = NSRect(x: bounds.minX, y: bounds.minY, width: width, height: bounds.height)
        worktrees.frame = listFrame
        evidence.frame = NSRect(x: listFrame.maxX + dividerThickness, y: bounds.minY,
                                width: availableWidth - width, height: bounds.height)
        needsDisplay = true
    }

    func positionInitialPanes() { placePanes(preferredListWidth: Self.initialListWidth) }

    func splitView(_ splitView: NSSplitView, resizeSubviewsWithOldSize oldSize: NSSize) {
        let width = worktrees.frame.width
        placePanes(preferredListWidth: width > 0 ? width : Self.initialListWidth)
    }

    func splitView(_ splitView: NSSplitView, constrainMinCoordinate proposedMinimumPosition: CGFloat,
                   ofSubviewAt dividerIndex: Int) -> CGFloat {
        max(proposedMinimumPosition, bounds.minX + listWidthRange.lowerBound)
    }

    func splitView(_ splitView: NSSplitView, constrainMaxCoordinate proposedMaximumPosition: CGFloat,
                   ofSubviewAt dividerIndex: Int) -> CGFloat {
        min(proposedMaximumPosition, bounds.minX + listWidthRange.upperBound)
    }

    func splitView(_ splitView: NSSplitView, canCollapseSubview subview: NSView) -> Bool { false }
}

private struct EvidenceSelection: Equatable, Sendable {
    let project: ProjectBinding
    let id: String
    let worktree: String
    let round: Int
    let generation: Int
}

// BEGIN portable saved-test contract
// No state can be inferred from a reply that timed out. Only a successful
// same-host snapshot refresh after a launch can release that uncertain slot.
struct SavedTestsLaunchFence {
    private(set) var outstanding: Set<UUID> = []

    var blocksRead: Bool { !outstanding.isEmpty }

    mutating func started() -> UUID {
        let id = UUID()
        outstanding.insert(id)
        return id
    }

    mutating func answered(_ id: UUID, timedOut: Bool) {
        if !timedOut { outstanding.remove(id) }
    }

    mutating func refreshed(_ queuedBeforeRefresh: Set<UUID>) {
        outstanding.subtract(queuedBeforeRefresh)
    }
}

// The task journal supplies these rows. Reading them is never a verdict or
// authority to apply a workspace change.
struct SavedTestStage: Equatable {
    let id: String
    let names: [String]

    static func choices(in task: [String: Any]) -> [SavedTestStage] {
        guard let stages = task["stages"] as? [[String: Any]] else { return [] }
        var seen: Set<String> = []
        var choices: [SavedTestStage] = []
        for stage in stages {
            guard let id = stage["id"] as? String, !id.isEmpty, seen.insert(id).inserted else { return [] }
            guard let names = stage["requiredTests"] as? [String], !names.isEmpty,
                  names.allSatisfy({ !$0.isEmpty }), Set(names).count == names.count else { continue }
            choices.append(SavedTestStage(id: id, names: names))
        }
        return choices
    }

    func recorded(in task: [String: Any]) -> [String] {
        guard let round = task["attempt"] as? Int, round > 0,
              let all = task["tests"] as? [String: Any], let rows = all[id] as? [[String: Any]],
              rows.count == names.count, Set(rows.compactMap { $0["name"] as? String }) == Set(names) else { return [] }
        var lines = ["\nRecorded tests · \(id) (round \(round), last read)"]
        for row in rows {
            guard let name = row["name"] as? String,
                  let status = row["status"] as? String, !status.isEmpty else { return [] }
            let detail = row["detail"] as? String ?? ""
            lines.append("\(name): \(status)" + (detail.isEmpty ? "" : " \(detail)"))
            if let code = row["exitCode"] as? Int, code != 0 { lines.append("  Exit code: \(code)") }
            if let report = row["report"] as? String, !report.isEmpty { lines.append("  Report: \(report)") }
        }
        return lines
    }
}

struct SavedTestsForm: Equatable {
    let taskID: String
    let worktree: String
    let round: Int
    let stages: [SavedTestStage]
    let phase: String?
    let next: String?
    let snapshot: String?
    let hasReceipt: Bool?

    init?(_ task: [String: Any]?) {
        // Host runTask clears its decision previews, even for a test read.
        guard let task, task["running"] is NSNull, task["merge"] is NSNull,
              task["revert"] == nil || task["revert"] is NSNull,
              let id = task["id"] as? String, !id.isEmpty, let path = task["path"] as? String, path.hasPrefix("/"),
              let round = task["attempt"] as? Int, round > 0 else { return nil }
        let stages = SavedTestStage.choices(in: task)
        guard !stages.isEmpty else { return nil }
        self.taskID = id
        worktree = path
        self.round = round
        self.stages = stages
        phase = task["phase"] as? String
        next = task["next"] as? String
        snapshot = task["stamp"] as? String
        hasReceipt = task["receipt"] as? Bool
    }

    func parameters(stage: String) -> [String: Any]? {
        guard stages.contains(where: { $0.id == stage }) else { return nil }
        return ["seen": ["task": taskID, "attempt": round] as [String: Any],
                "run": ["action": "tests", "stage": stage]]
    }
}
// The legacy window's read-only scope projection consumes the saved host
// observation, never its cached tests, a diff preview, or translated row text.
enum HostScopeCheck {
    private static let prefix = "\nLatest host scope check: "
    private static let unverified = [prefix + "not verified."]
    private static let refresh = "Use Refresh worktrees to check again."
    static let archive = "\nScope evidence: archived final review. This is not a current worktree check."

    static func lines(in task: [String: Any], isCurrent: Bool) -> [String] {
        guard task["legacy"] as? Bool == false else { return [] }
        guard isCurrent, let running = task["running"] else { return unverified }
        if !(running is NSNull) {
            guard let work = running as? [String: Any], !work.isEmpty else { return unverified }
            return [prefix + "waiting for the worktree to become idle."]
        }
        guard let checks = task["redlines"] as? [String: Any], let state = checks["state"] as? String else {
            return unverified
        }
        switch state {
        case "waiting", "checking":
            return [prefix + "not verified yet."]
        case "error":
            return [prefix + "could not verify the worktree scope.", refresh]
        case "ready":
            break
        default:
            return unverified
        }
        guard let scope = checks["scope"] as? String,
              let merged = task["merged"] as? Bool, let outcome = task["outcome"],
              let rows = checks["rows"] as? [[String: Any]], !rows.isEmpty else { return unverified }
        let kind = (outcome as? [String: Any])?["kind"] as? String
        guard outcome is NSNull || kind != nil else { return unverified }
        var outside: Set<String> = []
        for row in rows {
            // The shared host always projects an array, including for rows with no outside files.
            guard let paths = row["outside"] as? [String], paths.allSatisfy({ !$0.isEmpty }) else { return unverified }
            outside.formUnion(paths)
        }
        let archived = merged || ["merged", "merged_with_warning", "external_map_applied", "merge_reverted"]
            .contains(kind ?? "")
        if archived {
            // The runtime supplies the archived scope after integration/revert,
            // not a scan of the worktree as it exists today.
            return scope == "clean" && outside.isEmpty ? [archive] : unverified
        }
        switch scope {
        case "violated" where !outside.isEmpty:
            return [prefix + "changes outside the frozen role scope."]
                + outside.sorted().map { "  \($0)" } + [refresh]
        case "violated":
            // The host also projects Scope/Failed when it cannot compute scope.
            return [prefix + "could not verify the worktree scope.", refresh]
        case "clean" where outside.isEmpty:
            return [prefix + "no outside-scope changes reported.", refresh]
        default:
            return unverified
        }
    }
}

// END portable saved-test contract

private struct TaskChangesRead: Equatable, Sendable {
    let files: [String]
    let diff: String
    let truncated: Bool

    init?(_ value: Any?) {
        guard let state = value as? [String: Any], let files = state["files"] as? [String],
              let diff = state["diff"] as? String, let truncated = state["truncated"] as? Bool else { return nil }
        self.files = files
        self.diff = diff
        self.truncated = truncated
    }
}

private struct CurrentTaskChanges: Equatable, Sendable {
    let selection: EvidenceSelection
    let changes: TaskChangesRead
    let stamp: String?
}

private struct DeliveryArchive: Equatable, Sendable {
    let id: String
    let snapshot: String
    let files: [String]

    init?(_ state: [String: Any]) {
        guard let id = state["id"] as? String, !id.isEmpty,
              let delivery = state["delivery"] as? [String: Any], delivery["hasDiff"] as? Bool == true,
              let snapshot = delivery["snapshot"] as? String, !snapshot.isEmpty,
              let files = delivery["files"] as? [String] else { return nil }
        self.id = id
        self.snapshot = snapshot
        self.files = files
    }
}

private enum TaskHistoryPage: String, CaseIterable, Sendable { case latest, newer, older, earliest }
private enum TaskHistoryAction: Sendable {
    case page(TaskHistoryPage)
    case delivery(DeliveryArchive)
}

@MainActor
private final class TaskHistorySheet: NSObject {
    let binding: EvidenceSelection
    let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 700, height: 525),
                          styleMask: [.titled], backing: .buffered, defer: false)
    var request: ((TaskHistoryAction) -> Void)?
    var dismiss: (() -> Void)?
    private let heading = NSTextField(labelWithString: "")
    private let pageLabel = NSTextField(labelWithString: "")
    private let diffHeading = NSTextField(labelWithString: "")
    private let status = NSTextField(labelWithString: "")
    private let activity = NSTextView()
    private let patch = NSTextView()
    private let stages = NSPopUpButton()
    private var choices: [DeliveryArchive] = []
    private var loaded: (DeliveryArchive, TaskChangesRead)?
    private var allowed = false
    private var busy = false
    private lazy var pageButtons = TaskHistoryPage.allCases.enumerated().map { index, page in
        let button = NSButton(title: page.rawValue.capitalized, target: self, action: #selector(turnPage(_:)))
        button.tag = index
        identifyControl(button, "history." + page.rawValue)
        return button
    }
    private lazy var read = NSButton(title: "Read delivery changes", target: self, action: #selector(readDelivery))
    private lazy var done = NSButton(title: "Close", target: self, action: #selector(closeSheet))

    init(binding: EvidenceSelection) {
        self.binding = binding
        super.init()
        window.title = "Task history"
        window.isReleasedWhenClosed = false
        let body = NSView(frame: NSRect(x: 0, y: 0, width: 700, height: 525))
        window.contentView = body
        func place(_ view: NSView, _ x: CGFloat, _ y: CGFloat, _ width: CGFloat, _ height: CGFloat) {
            view.frame = NSRect(x: x, y: y, width: width, height: height)
            body.addSubview(view)
        }
        for (control, id) in [(heading as NSView, "history.task"), (pageLabel, "history.page"),
                              (activity, "history.log"), (patch, "history.diff"), (stages, "history.stage"),
                              (read, "history.read-stage"), (diffHeading, "history.diff-heading"),
                              (status, "history.status"), (done, "history.close")] {
            identifyControl(control, id)
        }
        heading.stringValue = "Task: " + binding.id + " · Round: " + String(binding.round)
        heading.toolTip = binding.worktree
        for label in [heading, pageLabel, diffHeading, status] {
            label.lineBreakMode = .byTruncatingTail
        }
        heading.font = .boldSystemFont(ofSize: NSFont.systemFontSize)
        place(heading, 16, 489, 668, 20)
        place(pageLabel, 16, 452, 320, 22)
        for (idx, button) in pageButtons.enumerated() { place(button, 350 + CGFloat(idx) * 83, 450, 80, 26) }
        place(scroll(for: activity), 16, 276, 668, 164)
        stages.target = self
        stages.action = #selector(changeStage)
        stages.setAccessibilityLabel("Saved delivery stage")
        place(stages, 16, 239, 290, 26)
        place(read, 318, 239, 176, 26)
        place(diffHeading, 16, 210, 668, 22)
        place(scroll(for: patch), 16, 51, 668, 151)
        place(status, 16, 12, 548, 22)
        place(done, 592, 9, 92, 28)
        done.keyEquivalent = "\u{1b}"
    }

    private func scroll(for text: NSTextView) -> NSScrollView {
        let size = NSSize(width: 668, height: 164)
        let scroll = NSScrollView(frame: NSRect(origin: .zero, size: size))
        scroll.hasVerticalScroller = true
        scroll.borderType = .bezelBorder
        let viewSize = scroll.contentSize
        text.frame = NSRect(origin: .zero, size: viewSize)
        text.minSize = NSSize(width: 0, height: viewSize.height)
        text.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
        text.isVerticallyResizable = true
        text.isHorizontallyResizable = false
        text.autoresizingMask = [.width]
        text.textContainer?.size = NSSize(width: viewSize.width, height: CGFloat.greatestFiniteMagnitude)
        text.textContainer?.widthTracksTextView = true
        text.isEditable = false
        text.isSelectable = true
        text.isRichText = false
        text.textContainerInset = NSSize(width: 4, height: 4)
        text.font = .monospacedSystemFont(ofSize: 11, weight: .regular)
        scroll.documentView = text
        return scroll
    }

    private func show(_ view: NSTextView, _ value: String) {
        guard view.string != value else { return }
        view.string = value
        view.scrollRangeToVisible(NSRange(location: 0, length: 0))
    }

    func render(_ task: [String: Any]?, busy: Bool) {
        self.allowed = task != nil
        self.busy = busy
        let log = task?["log"] as? [String: Any]
        let newer = log?["newer"] as? Bool == true
        let older = log?["older"] as? Bool == true
        let rows = log?["rows"] as? [[String: Any]] ?? []
        let page = log?["page"] as? Int ?? 0
        let count = log?["pages"] as? Int ?? 0
        let heading = newer ? "Earlier journal entries" : "Latest journal entries"
        // A host refresh may retain older rows without their previous page number.
        let reliablePage = !rows.isEmpty && page > 0 && page <= count
            && newer == (page > 1) && older == (page < count)
        pageLabel.stringValue = task == nil ? "Task or round changed" :
            heading + (reliablePage ? " · Page \(page) of \(count)" : "")
        if task == nil {
            show(activity, "Close this sheet and select the current worktree again.")
        } else if rows.isEmpty {
            show(activity, "No recorded journal entries on this page.")
        } else {
            show(activity, rows.map { row in
                let source = (row["source"] as? [String: Any])?["text"] as? String
                let at = row["fullTime"] as? String ?? row["time"] as? String
                let facts = [at, row["facts"] as? String, row["title"] as? String].compactMap { $0 }
                return (facts + [source, row["detail"] as? String].compactMap { $0 })
                    .filter { !$0.isEmpty }.joined(separator: " · ")
            }.joined(separator: "\n\n"))
        }
        for (index, enabled) in [true, newer, older, older].enumerated() {
            pageButtons[index].isEnabled = allowed && !busy && enabled
        }

        let next = (task?["stages"] as? [[String: Any]] ?? []).compactMap(DeliveryArchive.init)
        if choices != next {
            let previous = selected
            choices = next
            stages.removeAllItems()
            if choices.isEmpty { stages.addItem(withTitle: "No saved stage changes") }
            else {
                stages.addItems(withTitles: choices.map(\.id))
                if let previous, let i = choices.firstIndex(of: previous) { stages.selectItem(at: i) }
            }
        }
        if let loaded, !choices.contains(loaded.0) { self.loaded = nil }
        stages.isEnabled = allowed && !choices.isEmpty && !busy
        renderPatch()
    }

    func begin() { status.stringValue = "Reading from the host…" }
    func fail(_ problem: String) {
        status.stringValue = problem
        status.toolTip = problem
    }
    func finish() {
        status.stringValue = ""
        status.toolTip = nil
    }
    func reveal(_ delivery: DeliveryArchive, _ changes: TaskChangesRead) {
        loaded = (delivery, changes)
        renderPatch()
    }
    func clearDelivery() {
        loaded = nil
        renderPatch()
    }
    var selected: DeliveryArchive? {
        let index = stages.indexOfSelectedItem
        return choices.indices.contains(index) ? choices[index] : nil
    }
    private func renderPatch() {
        read.isEnabled = allowed && !busy && selected != nil
        guard let selected, let loaded, selected == loaded.0 else {
            diffHeading.stringValue = "Saved delivery changes · historical only"
            show(patch, choices.isEmpty ? "No saved change snapshot for this task."
                 : "Select a stage and read its saved delivery. This is not the current worktree.")
            return
        }
        let changes = loaded.1
        diffHeading.stringValue = "Stage " + selected.id + " delivery changes · historical"
            + (changes.truncated ? " · truncated" : "")
        let files = changes.files.isEmpty ? "No recorded changed files." : changes.files.joined(separator: ", ")
        show(patch, files + "\n\n" + changes.diff)
    }

    @objc private func changeStage() { renderPatch() }
    @objc private func turnPage(_ sender: NSButton) {
        let pages = TaskHistoryPage.allCases
        guard allowed, !busy, sender.isEnabled, pages.indices.contains(sender.tag) else { return }
        request?(.page(pages[sender.tag]))
    }
    @objc private func readDelivery() {
        guard allowed, !busy, let selected else { return }
        request?(.delivery(selected))
    }
    @objc private func closeSheet() { dismiss?() }
}

@MainActor
private final class Desktop: NSObject, NSApplicationDelegate, NSTableViewDataSource, NSTableViewDelegate {
    private let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1050, height: 680),
                                  styleMask: [.titled, .closable, .miniaturizable, .resizable],
                                  backing: .buffered, defer: false)
    private let status = NSTextField(labelWithString: "Starting Coevon host…")
    private let title = NSTextField(labelWithString: "No project open")
    private let table = NSTableView()
    private let detail = NSTextView()
    private var cards: [[String: Any]] = []
    private var selectedID: String?
    // The host streams changed scopes, not a new task frame on every open.
    // Keep its selection distinct from what this window has asked to show.
    private var hostTask: [String: Any]?
    private var selectionGeneration = 0
    private var openingSelection = false
    private var refreshingTable = false
    private var host: Host?
    private var hostReady = false
    private var project: ProjectBinding?
    private var projectBusy = false
    private var strict = false
    private var mapSteps: [MappedStep] = []
    private var mapReadGeneration = 0
    private var mapLoading = false
    private var mapProblem: String?
    private var draft: [QueueEntry] = []
    private var draftBusy = false
    private var draftError: String?
    private var preparing = false
    private var prepareRequested = false
    private var limitsSaving = false
    private var queueSheet: DispatchQueueSheet?
    private var review: [String: Any]?
    private var task: [String: Any]?
    private var currentChanges: CurrentTaskChanges?
    private var readingCurrent: EvidenceSelection?
    private var taskHistory: TaskHistorySheet?
    private var readingHistory = false
    private var savedTestsGeneration = 0
    private var pendingTaskLaunches = SavedTestsLaunchFence()
    private var lifecyclePending: LifecycleBinding?
    private var revertBusy = false
    private var revertGeneration = 0
    private struct TaskBinding: Equatable {
        let project: ProjectBinding
        let id: String
        let round: Int
        let stamp: String
    }
    private lazy var runStageButton = NSButton(title: "Start next stage…", target: self, action: #selector(runStage))
    private lazy var readTestsButton = NSButton(title: "Read saved tests…", target: self, action: #selector(readTests))
    private lazy var diffButton = NSButton(title: "Load changes", target: self, action: #selector(loadChanges))
    private lazy var historyButton = NSButton(title: "Task history…", target: self, action: #selector(openTaskHistory))
    private lazy var manualButton = NSButton(title: "Review stage…", target: self, action: #selector(reviewStage))
    private lazy var stopButton = NSButton(title: "Stop stage…", target: self, action: #selector(stopStage))
    private lazy var recoverButton = NSButton(title: "Recover interrupted run…", target: self,
                                               action: #selector(recoverInterruptedRun))
    private lazy var retryButton = NSButton(title: "Start new round…", target: self,
                                             action: #selector(retryWorktree))
    private lazy var acceptanceButton = NSButton(title: "Review acceptance…", target: self,
                                                 action: #selector(reviewAcceptance))
    private lazy var mergePreviewButton = NSButton(title: "Prepare merge preview…", target: self,
                                                   action: #selector(prepareMergePreview))
    private lazy var confirmMergeButton = NSButton(title: "Confirm integration…", target: self,
                                                   action: #selector(confirmMerge))
    private lazy var discardButton = NSButton(title: "Discard preview…", target: self,
                                               action: #selector(discardMerge))
    private lazy var prepareRevertButton = NSButton(title: "Prepare revert…", target: self,
                                                    action: #selector(prepareRevert))
    private lazy var reviewRevertButton = NSButton(title: "Review revert…", target: self,
                                                   action: #selector(reviewRevert))
    private lazy var openButton = NSButton(title: "Open project map…", target: self,
                                           action: #selector(openProject))
    private lazy var refreshButton = NSButton(title: "Refresh worktrees", target: self,
                                              action: #selector(refresh))
    private lazy var queueButton = NSButton(title: "Dispatch queue…", target: self,
                                            action: #selector(openQueue))
    private lazy var strictButton = NSButton(title: "Enable strict workflow…", target: self,
                                             action: #selector(enableStrict))
    private lazy var limitsButton = NSButton(title: "Edit run limits…", target: self,
                                             action: #selector(editLimits))

    private lazy var reviewButton = NSButton(title: "Prepare dispatch…", target: self,
                                             action: #selector(prepareReview))
    private lazy var editReviewButton = NSButton(title: "Edit role or scope…", target: self,
                                                 action: #selector(editReview))
    private lazy var checkButton = NSButton(title: "Check permissions", target: self,
                                            action: #selector(checkReview))
    private lazy var confirmButton = NSButton(title: "Confirm dispatch…", target: self,
                                              action: #selector(confirmReview))
    private lazy var closeReviewButton = NSButton(title: "Close review", target: self,
                                                  action: #selector(closeReview))

    func applicationDidFinishLaunching(_ notification: Notification) {
        window.title = "Coevon"
        window.contentMinSize = NSSize(width: 740, height: 510)
        installMenu()
        let toolbar = NSStackView(views: [openButton, refreshButton, queueButton, reviewButton, strictButton])
        let reviewActions = NSStackView(views: [editReviewButton, limitsButton, checkButton, confirmButton, closeReviewButton])
        let identifiers: [(NSView, String)] = [
            (table, "worktree.table"), (detail, "worktree.detail"), (status, "workspace.status"),
            (queueButton, "dispatch.queue"), (reviewButton, "dispatch.prepare"),
            (checkButton, "dispatch.check"), (confirmButton, "dispatch.confirm"),
            (readTestsButton, "worktree.tests"), (diffButton, "worktree.diff"),
            (manualButton, "worktree.manual"), (acceptanceButton, "worktree.accept"),
            (mergePreviewButton, "worktree.preview"), (confirmMergeButton, "worktree.integrate"), (historyButton, "worktree.history"),
            (discardButton, "worktree.discard"), (runStageButton, "worktree.start"),
            (recoverButton, "worktree.recover"), (retryButton, "worktree.retry"),
            (prepareRevertButton, "worktree.prepare-revert"), (reviewRevertButton, "worktree.review-revert")
        ]
        for (view, id) in identifiers { identifyControl(view, id) }
        reviewButtons()
        for (key, label, width) in [("title", "Task", 155.0), ("attempt", "Round", 52.0), ("phase", "Phase", 105.0)] {
            let col = NSTableColumn(identifier: NSUserInterfaceItemIdentifier(key))
            col.title = label
            col.width = width
            table.addTableColumn(col)
        }
        table.dataSource = self
        table.delegate = self
        table.autoresizingMask = [.width]
        table.columnAutoresizingStyle = .uniformColumnAutoresizingStyle
        detail.isEditable = false
        detail.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        let windowSize = window.contentRect(forFrameRect: window.frame).size
        let list = NSScrollView()
        list.hasVerticalScroller = true
        let right = NSScrollView()
        right.hasVerticalScroller = true
        let panes = WorktreeSplitView(size: NSSize(width: windowSize.width - 32, height: 240),
                                      worktrees: list, evidence: right)
        table.frame = NSRect(origin: .zero, size: list.contentSize)
        list.documentView = table
        let detailSize = right.contentSize
        detail.frame = NSRect(origin: .zero, size: detailSize)
        detail.minSize = NSSize(width: 0, height: detailSize.height)
        let textLimit = CGFloat.greatestFiniteMagnitude
        detail.maxSize = NSSize(width: textLimit, height: textLimit)
        detail.autoresizingMask = [.width]
        detail.isHorizontallyResizable = false
        detail.isVerticallyResizable = true
        detail.textContainer?.size = NSSize(width: detailSize.width, height: textLimit)
        detail.textContainer?.widthTracksTextView = true
        right.documentView = detail
        let stageActions = NSStackView(views: [runStageButton, readTestsButton, diffButton, manualButton, stopButton])
        let integrationActions = NSStackView(views: [acceptanceButton, mergePreviewButton, confirmMergeButton, discardButton])
        let lifecycleActions = NSStackView(views: [recoverButton, retryButton, prepareRevertButton, reviewRevertButton, historyButton])
        let root = NSStackView(views: [toolbar, reviewActions, stageActions, integrationActions,
                                       lifecycleActions, status, title, panes])
        root.orientation = .vertical
        root.alignment = .leading
        root.spacing = 12
        root.edgeInsets = NSEdgeInsets(top: 16, left: 16, bottom: 16, right: 16)
        root.frame = NSRect(origin: .zero, size: windowSize)
        window.contentView = root
        NSLayoutConstraint.activate([
            panes.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -32),
            panes.heightAnchor.constraint(greaterThanOrEqualToConstant: 230),
            title.widthAnchor.constraint(lessThanOrEqualTo: panes.widthAnchor),
            status.widthAnchor.constraint(lessThanOrEqualTo: panes.widthAnchor),
        ])
        title.lineBreakMode = .byTruncatingMiddle
        status.lineBreakMode = .byTruncatingTail
        window.center()
        window.makeKeyAndOrderFront(nil)
        root.layoutSubtreeIfNeeded()
        panes.positionInitialPanes()
        armSmokeTest()

        // A build embeds the matching executable in Contents/Helpers. No PATH or
        // arbitrary project executable lookup when opening an untrusted project.
        let executable = Bundle.main.bundleURL.appendingPathComponent("Contents/Helpers/coevon-host")
        do {
            host = try Host(url: executable, onState: { [weak self] bytes in
                DispatchQueue.main.async { self?.received(bytes) }
            }, onError: { [weak self] problem in
                DispatchQueue.main.async {
                    guard let self else { return }
                    self.status.stringValue = problem
                    if problem != Host.replyTimeout {
                        self.hostReady = false
                        self.reviewButtons()
                        self.syncQueue()
                        self.syncTaskHistory()
                    }
                }
            })
        } catch {
            status.stringValue = "Could not start the packaged Coevon host."
        }
    }

    private func installMenu() {
        let main = NSMenu()
        let appItem = NSMenuItem()
        appItem.submenu = NSMenu(title: "Coevon")
        appItem.submenu?.addItem(withTitle: "Quit Coevon", action: #selector(NSApplication.terminate(_:)),
                                 keyEquivalent: "q")
        main.addItem(appItem)
        let fileItem = NSMenuItem()
        let fileMenu = NSMenu(title: "File")
        let open = fileMenu.addItem(withTitle: "Open Project Map…", action: #selector(openProject),
                                    keyEquivalent: "o")
        open.target = self
        let external = fileMenu.addItem(withTitle: "Open Map with a Repository…",
                                        action: #selector(openBoundProject), keyEquivalent: "")
        external.target = self
        fileItem.submenu = fileMenu
        main.addItem(fileItem)
        let editItem = NSMenuItem()
        let editMenu = NSMenu(title: "Edit")
        for (title, action, key) in [("Cut", "cut:", "x"), ("Copy", "copy:", "c"),
                                     ("Paste", "paste:", "v"), ("Select All", "selectAll:", "a")] {
            editMenu.addItem(withTitle: title, action: NSSelectorFromString(action), keyEquivalent: key)
        }
        editItem.submenu = editMenu
        main.addItem(editItem)
        NSApplication.shared.mainMenu = main
    }

    // Optional explicit startup paths are equivalent to the native open panels.
    // Nothing in the command line can enable strict mode or confirm a workflow.
    private func openLaunchProject() {
        let args = Array(CommandLine.arguments.dropFirst())
        guard args.contains("--map") || args.contains("--repo") else { return }
        let usage = "Use --map /absolute/map.json [--repo /absolute/repository]."
        guard let mapIndex = args.firstIndex(of: "--map"), args.filter({ $0 == "--map" }).count == 1,
              args.indices.contains(mapIndex + 1), args[mapIndex + 1].hasPrefix("/") else {
            status.stringValue = usage
            return
        }
        var repo: String?
        if let index = args.firstIndex(of: "--repo") {
            guard args.filter({ $0 == "--repo" }).count == 1, args.indices.contains(index + 1),
                  args[index + 1].hasPrefix("/") else { status.stringValue = usage; return }
            repo = args[index + 1]
        }
        requestProject(args[mapIndex + 1], repository: repo)
    }

    @objc private func openProject() { chooseMap(bindRepository: false) }
    @objc private func openBoundProject() { chooseMap(bindRepository: true) }

    private func chooseMap(bindRepository: Bool) {
        guard openButton.isEnabled, window.attachedSheet == nil else { return }
        let picker = NSOpenPanel()
        picker.canChooseDirectories = false
        picker.allowsMultipleSelection = false
        picker.prompt = "Open Map"
        picker.beginSheetModal(for: window) { [weak self] response in
            guard response == .OK, let self, let path = picker.url?.path else { return }
            DispatchQueue.main.async {
                guard self.openButton.isEnabled else { return }
                if bindRepository {
                    let repo = NSOpenPanel()
                    repo.canChooseFiles = false
                    repo.canChooseDirectories = true
                    repo.allowsMultipleSelection = false
                    repo.prompt = "Use Repository"
                    repo.beginSheetModal(for: self.window) { [weak self] reply in
                        guard reply == .OK, let folder = repo.url?.path else { return }
                        self?.requestProject(path, repository: folder)
                    }
                } else {
                    self.requestProject(path, repository: nil)
                }
            }
        }
    }

    private func requestProject(_ path: String, repository: String?) {
        guard openButton.isEnabled, let host else { return }
        var parameters = ["map": path]
        if let repository { parameters["repo"] = repository }
        projectBusy = true
        reviewButtons()
        host.send("openProject", parameters: parameters) { [weak self] error in
            DispatchQueue.main.async {
                guard let self else { return }
                self.projectBusy = false
                self.reviewButtons()
                if let error { self.status.stringValue = error }
                else if self.mapProblem != nil { self.loadSteps(for: self.project) }
                self.renderSelectedTask()
                self.advanceSmokeTest()
            }
        }
    }

    @objc private func enableStrict() {
        guard hostReady, !strict, window.attachedSheet == nil else { return }
        let alert = NSAlert()
        alert.messageText = "Enable the strict workflow?"
        alert.informativeText = "This enables dispatch review, task worktrees and acceptance in Coevon. It does not start a task or relax Unix execution controls."
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Enable")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self, self.hostReady, !self.strict else { return }
            self.host?.send("setExtension", parameters: ["name": "strict", "on": true])
        }
    }

    private var mayChangeDraft: Bool {
        hostReady && project != nil && !projectBusy && review == nil && !preparing
            && !prepareRequested && !draftBusy
    }

    @objc private func openQueue() {
        guard queueButton.isEnabled, window.attachedSheet == nil else { return }
        let current = project
        let sheet = DispatchQueueSheet(submit: { [weak self] action in
            guard let self, self.project == current else { return }
            self.changeDraft(action)
        }, dismiss: { [weak self] in
            guard let self, let sheet = self.queueSheet else { return }
            self.window.endSheet(sheet.window)
        })
        draftError = nil
        queueSheet = sheet
        syncQueue()
        window.beginSheet(sheet.window) { [weak self] _ in
            self?.queueSheet = nil
            self?.reviewButtons()
            DispatchQueue.main.async { [weak self] in self?.advanceSmokeTest() }
        }
    }

    private func syncQueue() {
        queueSheet?.show(steps: mapSteps, entries: draft, editable: mayChangeDraft,
                         loading: mapLoading, problem: mapProblem, requestError: draftError)
    }

    private func changeDraft(_ action: DispatchQueueSheet.Action) {
        guard mayChangeDraft, let host else { return }
        let method: String
        let args: [String: Any]
        switch action {
        case .add(let ids):
            let visible = Set(mapSteps.map(\.id))
            guard !ids.isEmpty, !mapLoading, mapProblem == nil, ids.allSatisfy(visible.contains) else { return }
            method = "addTodos"
            args = ["steps": ids]
        case .check(let entry):
            guard draft.contains(entry) else { return }
            method = "checkTodo"
            args = ["key": entry.key, "on": !entry.checked]
        case .note(let entry, let note):
            guard entry.editable, draft.contains(entry) else { return }
            method = "editTodo"
            args = ["key": entry.key, "note": note]
        }
        draftBusy = true
        draftError = nil
        reviewButtons()
        syncQueue()
        host.send(method, parameters: args) { [weak self] error in
            DispatchQueue.main.async {
                guard let self else { return }
                self.draftBusy = false
                self.draftError = error
                self.reviewButtons()
                self.syncQueue()
                self.advanceSmokeTest()
            }
        }
    }

    @objc private func refresh() {
        guard refreshButton.isEnabled, let host else { return }
        let previousLaunches = pendingTaskLaunches.outstanding
        if previousLaunches.isEmpty {
            host.send("refreshTasks")
            return
        }
        host.send("refreshTasks") { [weak self] error in
            DispatchQueue.main.async {
                guard let self, self.host === host, error == nil else { return }
                // Task state precedes the reply; a launch queued later must
                // still wait for its own acknowledgement and running state.
                self.pendingTaskLaunches.refreshed(previousLaunches)
                self.taskButtons()
                self.redrawIntegrationAdvice()
            }
        }
    }

    @objc private func prepareReview() {
        guard reviewButton.isEnabled, window.attachedSheet == nil, let host else { return }
        prepareRequested = true
        reviewButtons()
        sendTrackedLaunch(host, method: "prepareReview", parameters: [:]) { [weak self] _ in
            self?.prepareRequested = false
            self?.reviewButtons()
            self?.advanceSmokeTest()
        }
    }

    @objc private func checkReview() {
        guard checkButton.isEnabled else { return }
        host?.send("checkReview")
    }

    @objc private func closeReview() {
        guard closeReviewButton.isEnabled else { return }
        host?.send("closeReview")
    }

    private func reviewButtons() {
        let ready = hostReady && strict && !limitsSaving && review?["ready"] as? Bool == true
            && review?["busy"] as? Bool != true
        let shown = draft.filter(\.checked).count
        openButton.isEnabled = hostReady && !projectBusy && review == nil && !preparing
            && !prepareRequested && !draftBusy && queueSheet == nil
        refreshButton.isEnabled = hostReady && project != nil && !projectBusy && review == nil
        strictButton.isHidden = strict
        strictButton.isEnabled = hostReady && !strict && !projectBusy
        queueButton.isEnabled = mayChangeDraft && queueSheet == nil
        reviewButton.title = shown == 0 ? "Prepare dispatch…" : "Prepare dispatch (\(shown))…"
        reviewButton.isEnabled = strict && mayChangeDraft && shown > 0 && queueSheet == nil
        editReviewButton.isEnabled = hostReady && strict && !limitsSaving && review?["busy"] as? Bool != true
            && review?["revision"] is String
            && !((review?["roles"] as? [[String: Any]]) ?? []).isEmpty
        limitsButton.isEnabled = hostReady && strict && !limitsSaving && review?["busy"] as? Bool != true
            && review?["revision"] is String
        checkButton.isEnabled = ready
        confirmButton.isEnabled = ready && review?["passed"] as? Bool == true
            && review?["revision"] is String
        closeReviewButton.isEnabled = hostReady && review != nil && !limitsSaving
        table.isEnabled = hostReady && !projectBusy && review == nil
        taskButtons()
        redrawIntegrationAdvice()
    }

    @objc private func editLimits() {
        guard limitsButton.isEnabled, let token = review?["revision"] as? String else { return }
        let original = DraftRunLimits(state: review?["limits"] as? [String: Any])
        let actions = NSTextField(string: original.actions.map { String($0) } ?? "")
        let minutes = NSTextField(string: original.minutes.map { String($0) } ?? "")
        actions.placeholderString = "Unlimited"
        minutes.placeholderString = "Unlimited"
        let fields = NSStackView(views: [NSTextField(labelWithString: "Actions per round"), actions,
                                       NSTextField(labelWithString: "Minutes per round"), minutes])
        fields.orientation = .vertical
        fields.alignment = .leading
        fields.spacing = 6
        for input in [actions, minutes] { input.widthAnchor.constraint(equalToConstant: 250).isActive = true }
        fields.frame = NSRect(origin: .zero, size: fields.fittingSize)
        let alert = NSAlert()
        alert.messageText = "Set run limits"
        alert.informativeText = "Use positive whole numbers or leave a field blank. Check the revised dispatch again before confirming."
        alert.accessoryView = fields
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Save limits")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self, let host = self.host,
                  self.limitsButton.isEnabled, self.review?["revision"] as? String == token else { return }
            guard let value = DraftRunLimits(actions: actions.stringValue, minutes: minutes.stringValue) else {
                self.status.stringValue = "Limits must be positive whole numbers or blank."
                return
            }
            guard value != original else { return }
            self.limitsSaving = true
            self.reviewButtons()
            var params = value.parameters
            params["revision"] = token
            host.send("setLimits", parameters: params) { [weak self] error in
                DispatchQueue.main.async {
                    guard let self else { return }
                    self.limitsSaving = false
                    self.reviewButtons()
                    if let error { self.status.stringValue = error }
                }
            }
        }
    }

    private struct DispatchEdit {
        let label: String
        let method: String
        var params: [String: Any]
        var initial: String? = nil
    }

    private func mayEdit(_ token: String) -> Bool {
        guard editReviewButton.isEnabled, review?["revision"] as? String == token else {
            status.stringValue = "The dispatch review changed. Open the current editor first."
            return false
        }
        return true
    }

    @objc private func editReview() {
        guard editReviewButton.isEnabled, let token = review?["revision"] as? String,
              let roles = review?["roles"] as? [[String: Any]], !roles.isEmpty else { return }
        let popup = NSPopUpButton(frame: NSRect(x: 0, y: 0, width: 460, height: 28), pullsDown: false)
        for role in roles {
            popup.addItem(withTitle: "\(role["name"] ?? "") (\(role["id"] ?? ""))")
        }
        let alert = NSAlert()
        alert.messageText = "Choose a dispatch role"
        alert.accessoryView = popup
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Next")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self, self.mayEdit(token),
                  roles.indices.contains(popup.indexOfSelectedItem) else { return }
            let role = roles[popup.indexOfSelectedItem]
            DispatchQueue.main.async { self.chooseDispatchEdit(role, roles: roles, token: token) }
        }
    }

    private func chooseDispatchEdit(_ role: [String: Any], roles: [[String: Any]], token: String) {
        guard mayEdit(token), let id = role["id"] as? String else { return }
        let setting = role["setting"] as? [String: Any] ?? [:]
        let fields = [
            ("provider", "provider", "Implementing agent"), ("model", "model", "Implementing model"),
            ("effort", "effort", "Implementing effort"), ("reviewer", "reviewer", "Reviewer"),
            ("reviewAgent", "review_agent", "Review agent"), ("reviewModel", "review_model", "Review model"),
            ("reviewEffort", "review_effort", "Review effort"),
        ]
        var edits = fields.map { key, source, label in
            DispatchEdit(label: label, method: "setRole", params: ["field": key],
                         initial: setting[source] as? String ?? "")
        }
        let enabled = role["files"] as? [String] ?? []
        for file in role["candidates"] as? [String] ?? enabled {
            let on = !enabled.contains(file)
            edits.append(DispatchEdit(label: (on ? "Allow " : "Remove ") + file,
                                      method: "setScope", params: ["file": file, "on": on]))
        }
        let dependencies = role["dependsOn"] as? [String] ?? []
        for other in roles {
            guard let otherID = other["id"] as? String, otherID != id else { continue }
            let on = !dependencies.contains(otherID)
            let title = other["name"] as? String ?? otherID
            edits.append(DispatchEdit(label: (on ? "Depend on " : "Remove dependency on ") + title,
                                      method: "setDependency", params: ["stage": otherID, "on": on]))
        }
        edits.append(DispatchEdit(label: "Add required test by name", method: "requireTest", params: [:], initial: ""))
        let popup = NSPopUpButton(frame: NSRect(x: 0, y: 0, width: 460, height: 28), pullsDown: false)
        for edit in edits { popup.addItem(withTitle: edit.label) }
        let alert = NSAlert()
        alert.messageText = "Choose one dispatch rule to edit"
        alert.accessoryView = popup
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Next")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self, self.mayEdit(token),
                  edits.indices.contains(popup.indexOfSelectedItem) else { return }
            let edit = edits[popup.indexOfSelectedItem]
            DispatchQueue.main.async { self.confirmDispatchEdit(edit, role: id, token: token) }
        }
    }

    private func confirmDispatchEdit(_ edit: DispatchEdit, role: String, token: String) {
        guard mayEdit(token) else { return }
        let alert = NSAlert()
        alert.messageText = edit.label
        alert.informativeText = "For role \(role). A changed review requires a new check before dispatch."
        var field: NSTextField?
        if let initial = edit.initial {
            let entry = NSTextField(frame: NSRect(x: 0, y: 0, width: 460, height: 26))
            entry.stringValue = initial
            alert.accessoryView = entry
            field = entry
        }
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Save change")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self, self.mayEdit(token) else { return }
            var params = edit.params
            if let field {
                let value = field.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
                if edit.method == "requireTest" {
                    guard !value.isEmpty else {
                        self.status.stringValue = "Enter a required test name."
                        return
                    }
                    params["name"] = value
                } else {
                    guard value != edit.initial else { return }
                    params["value"] = value
                }
            }
            params["role"] = role
            params["revision"] = token
            self.host?.send(edit.method, parameters: params)
        }
    }

    private var selectedRowID: String? {
        let row = table.selectedRow
        guard cards.indices.contains(row) else { return nil }
        return cards[row]["id"] as? String
    }

    // Cards and task detail are independent scopes. Do not reuse a previous
    // round's evidence during the gap between their two frames.
    private var cardMatchesHostRound: Bool {
        let row = table.selectedRow
        guard cards.indices.contains(row), let hostTask, let legacy = hostTask["legacy"] as? Bool else {
            return false
        }
        let card = cards[row]
        if let round = card["attempt"] as? Int {
            return !legacy && round > 0 && round == hostTask["attempt"] as? Int
        }
        // Only an explicitly legacy card and detail may agree without a
        // round. A new legacy card alone cannot authorize cached modern detail.
        return legacy && card["attempt"] is NSNull && card["group"] as? String == "legacy"
            && hostTask["attempt"] as? Int == 0
    }

    private var selectionIsCurrent: Bool {
        guard hostReady, project != nil, !projectBusy, review == nil, !openingSelection,
              cardMatchesHostRound, let id = selectedID, id == selectedRowID, id == hostTask?["id"] as? String,
              id == task?["id"] as? String else { return false }
        return true
    }

    private var versionedTaskIsCurrent: Bool {
        selectionIsCurrent && task?["legacy"] as? Bool == false
    }

    private func evidenceSelection() -> EvidenceSelection? {
        guard selectionIsCurrent, let project, let task, let id = task["id"] as? String,
              let path = task["path"] as? String, path.hasPrefix("/"),
              let attempt = task["attempt"] as? Int, attempt >= 0 else { return nil }
        return EvidenceSelection(project: project, id: id, worktree: path, round: attempt, generation: selectionGeneration)
    }

    private func displayedCurrentChanges() -> CurrentTaskChanges? {
        guard let currentChanges, currentChanges.selection == evidenceSelection(),
              currentChanges.changes == TaskChangesRead(task?["changes"]),
              currentChanges.stamp == task?["stamp"] as? String else { return nil }
        return currentChanges
    }

    private func taskBinding() -> TaskBinding? {
        guard strict, versionedTaskIsCurrent, let current = displayedCurrentChanges(),
              let stamp = current.stamp, !stamp.isEmpty else { return nil }
        return TaskBinding(project: current.selection.project, id: current.selection.id,
                           round: current.selection.round, stamp: stamp)
    }

    private func taskButtons() {
        let available = taskBinding() != nil && task?["running"] is NSNull
            && task?["merge"] is NSNull
        acceptanceButton.isEnabled = available && task?["next"] as? String == "accept"
            && task?["acceptBlocked"] as? String == nil && acceptanceProof() != nil
            && acceptanceEvidenceReady
        let next = task?["next"] as? String
        mergePreviewButton.isEnabled = available && (next == "merge" || next == "resolve")
        confirmMergeButton.isEnabled = mergeForm() != nil
        discardButton.isEnabled = discardablePreview() != nil
        diffButton.isEnabled = evidenceSelection() != nil && task?["running"] is NSNull && readingCurrent == nil
            && taskHistory == nil && !readingHistory
        historyButton.isEnabled = versionedTaskIsCurrent && readingCurrent == nil && taskHistory == nil
            && !readingHistory && evidenceSelection() != nil
        manualButton.isEnabled = stageForm() != nil
        stopButton.isEnabled = stopBinding() != nil
        recoverButton.isEnabled = lifecycleBinding(.recover) != nil
        retryButton.isEnabled = lifecycleBinding(.rework) != nil
        let mayRevert = revertBinding() != nil
        prepareRevertButton.isEnabled = mayRevert && task?["revert"] == nil
        reviewRevertButton.isEnabled = mayRevert && task?["revert"] is [String: Any]
        runStageButton.isEnabled = stageRequest() != nil
        readTestsButton.isEnabled = savedTestsBinding() != nil
        readTestsButton.toolTip = pendingTaskLaunches.blocksRead
            ? "Waiting for the host. Refresh worktrees if the request timed out." : nil
    }

    private struct StageRequest: Equatable {
        let project: ProjectBinding
        let id: String
        let round: Int
        let stage: String
        let action: String
        let expected: String
    }

    private func stageRequest() -> StageRequest? {
        guard strict, versionedTaskIsCurrent, let project, let task, let id = task["id"] as? String,
              let round = task["attempt"] as? Int, task["running"] is NSNull,
              let target = task["suggested"] as? String,
              let stage = (task["stages"] as? [[String: Any]])?.first(where: { $0["id"] as? String == target }) else { return nil }
        guard task["executionBlocked"] is NSNull else { return nil }
        let kind = stage["expected"] as? String
        if kind == "start", stage["startBlocked"] is NSNull {
            return StageRequest(project: project, id: id, round: round, stage: target, action: "implement", expected: "start")
        }
        if kind == "review", task["reviewBlocked"] is NSNull,
           let provider = stage["reviewProvider"] as? String, provider != "manual" {
            return StageRequest(project: project, id: id, round: round, stage: target, action: "review", expected: "review")
        }
        return nil
    }

    private func sendStageRequest(_ request: StageRequest) {
        guard let host else { return }
        sendTrackedLaunch(host, parameters: [
            "seen": ["task": request.id, "attempt": request.round] as [String: Any],
            "run": ["action": request.action, "stage": request.stage, "expected": request.expected],
        ])
    }

    private struct SavedTestsBinding: Equatable {
        let host: ObjectIdentifier
        let selected: EvidenceSelection
        let generation: Int
        let form: SavedTestsForm
    }

    private func savedTestsBinding() -> SavedTestsBinding? {
        guard strict, versionedTaskIsCurrent, !pendingTaskLaunches.blocksRead,
              !prepareRequested, !preparing, lifecyclePending == nil, !revertBusy,
              readingCurrent == nil, taskHistory == nil, !readingHistory,
              let host, let selected = evidenceSelection(), let form = SavedTestsForm(task),
              form.taskID == selected.id, form.worktree == selected.worktree,
              form.round == selected.round else { return nil }
        return SavedTestsBinding(host: ObjectIdentifier(host), selected: selected,
                                 generation: savedTestsGeneration, form: form)
    }

    @objc private func readTests() {
        guard window.attachedSheet == nil, let shown = savedTestsBinding() else { return }
        let alert = NSAlert()
        alert.messageText = "Read saved required tests"
        alert.informativeText = "Task: \(shown.selected.id) · Round \(shown.selected.round)\n"
            + "Worktree: \(shown.selected.worktree)\nThis reads recorded results; it does not run tests."
        let picker = NSPopUpButton(frame: NSRect(x: 0, y: 0, width: 360, height: 28), pullsDown: false)
        identifyControl(picker, "saved-tests.stage")
        picker.setAccessibilityLabel("Stage with required tests")
        picker.addItems(withTitles: shown.form.stages.map(\.id))
        picker.selectItem(at: 0)
        alert.accessoryView = picker
        let cancel = alert.addButton(withTitle: "Cancel")
        identifyControl(cancel, "saved-tests.cancel")
        cancel.keyEquivalent = "\r"
        let read = alert.addButton(withTitle: "Read saved results")
        identifyControl(read, "saved-tests.confirm")
        read.keyEquivalent = ""
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self else { return }
            guard shown == self.savedTestsBinding(), let host = self.host,
                  let stage = picker.selectedItem?.title, let parameters = shown.form.parameters(stage: stage) else {
                self.status.stringValue = "The task, round or stage changed. Select the test stage again."
                return
            }
            self.sendTrackedLaunch(host, parameters: parameters)
        }
    }

    @objc private func runStage() {
        guard let request = stageRequest() else { return }
        let alert = NSAlert()
        alert.messageText = "Start \(request.expected) for \(request.stage), round \(request.round)?"
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Start")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self, request == self.stageRequest() else { return }
            self.sendStageRequest(request)
        }
    }

    @objc private func loadChanges() {
        guard diffButton.isEnabled, let selection = evidenceSelection(), let host else { return }
        // Only an acknowledged request for live worktree changes may restore
        // review authority. The host uses the same changes field for history.
        readingCurrent = selection
        currentChanges = nil
        renderSelectedTask()
        host.send("taskDiff") { [weak self] error in
            DispatchQueue.main.async {
                guard let self, self.readingCurrent == selection else { return }
                self.readingCurrent = nil
                if error == nil, selection == self.evidenceSelection(),
                   let changes = TaskChangesRead(self.task?["changes"]) {
                    self.currentChanges = CurrentTaskChanges(selection: selection, changes: changes,
                                                             stamp: self.task?["stamp"] as? String)
                }
                self.renderSelectedTask()
            }
        }
    }

    @objc private func openTaskHistory() {
        guard historyButton.isEnabled, window.attachedSheet == nil,
              let binding = evidenceSelection(), versionedTaskIsCurrent else { return }
        // Even a history visit without a successful stage read requires an
        // explicit fresh Load changes before manual review/acceptance/integration.
        currentChanges = nil
        let sheet = TaskHistorySheet(binding: binding)
        taskHistory = sheet
        sheet.request = { [weak self, weak sheet] action in
            if let sheet { self?.readTaskHistory(action, in: sheet) }
        }
        sheet.dismiss = { [weak self, weak sheet] in
            if let sheet { self?.window.endSheet(sheet.window) }
        }
        renderSelectedTask()
        window.beginSheet(sheet.window) { [weak self, weak sheet] _ in
            guard let self, let sheet, self.taskHistory === sheet else { return }
            self.taskHistory = nil
            self.renderSelectedTask()
        }
    }

    private func syncTaskHistory() {
        guard let sheet = taskHistory else { return }
        let valid = versionedTaskIsCurrent && sheet.binding == evidenceSelection()
        sheet.render(valid ? task : nil, busy: readingHistory)
    }

    private func readTaskHistory(_ action: TaskHistoryAction, in sheet: TaskHistorySheet) {
        let selection = sheet.binding
        guard taskHistory === sheet, !readingHistory, versionedTaskIsCurrent,
              selection == evidenceSelection(), let host else { return }
        let method: String
        let parameters: [String: String]
        switch action {
        case .page(let page):
            method = "taskLog"
            parameters = ["page": page.rawValue]
        case .delivery(let delivery):
            guard delivery == sheet.selected else { return }
            currentChanges = nil
            sheet.clearDelivery()
            method = "stageDiff"
            parameters = ["stage": delivery.id]
        }
        readingHistory = true
        sheet.begin()
        syncTaskHistory()
        host.send(method, parameters: parameters) { [weak self, weak sheet] error in
            DispatchQueue.main.async {
                guard let self else { return }
                self.readingHistory = false
                self.renderSelectedTask()
                guard let sheet, self.taskHistory === sheet, self.versionedTaskIsCurrent,
                      selection == self.evidenceSelection() else { return }
                if let error { sheet.fail(error); return }
                if case .delivery(let shown) = action {
                    guard sheet.selected == shown, self.task?["stamp"] is NSNull,
                          let changes = TaskChangesRead(self.task?["changes"]), changes.files == shown.files else {
                        sheet.fail("The saved delivery changed. Reopen the current task history.")
                        return
                    }
                    sheet.reveal(shown, changes)
                }
                sheet.finish()
            }
        }
    }

    private struct StopBinding: Equatable {
        let project: ProjectBinding
        let task: String
        let round: Int
        let stage: String
        let started: UInt64
    }

    private func stopBinding() -> StopBinding? {
        guard versionedTaskIsCurrent, let project, let task, let id = task["id"] as? String,
              let round = task["attempt"] as? Int, let run = task["running"] as? [String: Any],
              run["id"] as? String == id, run["stoppable"] as? Bool == true, run["stopping"] as? Bool == false,
              let stage = run["stage"] as? String, let started = run["startedAt"] as? UInt64 else { return nil }
        return StopBinding(project: project, task: id, round: round, stage: stage, started: started)
    }

    @objc private func stopStage() {
        guard stopButton.isEnabled, let shown = stopBinding() else { return }
        let alert = NSAlert()
        alert.messageText = "Stop stage \(shown.stage) in \(shown.task), round \(shown.round)?"
        alert.informativeText = "The host will keep the worktree changes."
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Stop this stage")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self, shown == self.stopBinding() else { return }
            self.host?.send("stopTask", parameters: ["task": shown.task, "seen": [
                "attempt": shown.round, "stage": shown.stage, "startedAt": shown.started,
            ] as [String: Any]])
        }
    }

    private enum LifecycleAction: String, Sendable {
        case recover, rework
    }

    private struct LifecycleBinding: Equatable, Sendable {
        let project: ProjectBinding
        let id: String
        let worktree: String
        let round: Int
        let generation: Int
        let action: LifecycleAction
        let stage: String?
        let phase: String?
        let lastEvent: UInt64?
    }

    private func lifecycleBinding(_ action: LifecycleAction) -> LifecycleBinding? {
        // These operate on the journal, not the displayed diff. An
        // interrupted task may not have a readable change snapshot.
        guard strict, versionedTaskIsCurrent, lifecyclePending == nil, let project, let task,
              let id = task["id"] as? String, let worktree = task["path"] as? String, worktree.hasPrefix("/"),
              let round = task["attempt"] as? Int, task["next"] as? String == action.rawValue,
              task["running"] is NSNull, task["merge"] is NSNull else { return nil }
        let rows = (task["log"] as? [String: Any])?["rows"] as? [[String: Any]]
        return LifecycleBinding(project: project, id: id, worktree: worktree, round: round,
                                generation: selectionGeneration, action: action, stage: task["suggested"] as? String,
                                phase: task["phase"] as? String, lastEvent: rows?.compactMap { $0["seq"] as? UInt64 }.max())
    }

    @objc private func recoverInterruptedRun() {
        guard window.attachedSheet == nil, let shown = lifecycleBinding(.recover) else { return }
        let alert = NSAlert()
        alert.messageText = "Recover interrupted run?"
        alert.informativeText = "Task: \(shown.id) · Round \(shown.round)\nWorktree: \(shown.worktree)\n"
            + "The host checks that the old run no longer owns the worktree before marking it interrupted. "
            + "It keeps the files and does not start an agent."
        let cancel = alert.addButton(withTitle: "Cancel")
        identifyControl(cancel, "recover.cancel")
        cancel.keyEquivalent = "\r"
        let recover = alert.addButton(withTitle: "Mark interrupted")
        identifyControl(recover, "recover.apply")
        recover.keyEquivalent = ""
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn else { return }
            self?.submitLifecycle(shown)
        }
    }

    @objc private func retryWorktree() {
        guard window.attachedSheet == nil, let shown = lifecycleBinding(.rework) else { return }
        let alert = NSAlert()
        alert.messageText = "Start a new round?"
        alert.informativeText = "Task: \(shown.id) · Round \(shown.round)\nWorktree: \(shown.worktree)\n"
            + "The worktree files are kept. A new round does not accept, apply or run the changes."
        let reason = NSTextField(frame: NSRect(x: 0, y: 0, width: 440, height: 26))
        identifyControl(reason, "retry.reason")
        reason.placeholderString = "Reason for starting a new round"
        alert.accessoryView = reason
        let cancel = alert.addButton(withTitle: "Cancel")
        identifyControl(cancel, "retry.cancel")
        cancel.keyEquivalent = "\r"
        let retry = alert.addButton(withTitle: "Create new round")
        identifyControl(retry, "retry.apply")
        retry.keyEquivalent = ""
        let gate = ConfirmationInputGate(note: reason, external: nil, apply: retry)
        alert.beginSheetModal(for: window) { [weak self, gate] response in
            guard response == .alertSecondButtonReturn, gate.isReady else { return }
            self?.submitLifecycle(shown, reason: reason.stringValue)
        }
    }

    private func submitLifecycle(_ shown: LifecycleBinding, reason: String = "") {
        guard shown == lifecycleBinding(shown.action), let host else {
            status.stringValue = "The task or round changed. Check the current worktree first."
            return
        }
        let request: [String: Any]
        switch shown.action {
        case .recover:
            request = ["action": "recover"]
        case .rework:
            let why = reason.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !why.isEmpty else { return }
            request = ["action": "retry", "reason": why]
        }
        lifecyclePending = shown
        sendTrackedLaunch(host, parameters: ["seen": ["task": shown.id, "attempt": shown.round] as [String: Any],
                                             "run": request]) { [weak self] error in
            guard let self, self.lifecyclePending == shown else { return }
            self.lifecyclePending = nil
            if let error, self.selectionGeneration == shown.generation {
                self.status.stringValue = error
            }
        }
    }

    private func stageForm() -> (TaskBinding, [String: Any], [String: Any])? {
        guard let token = taskBinding(), let task, task["running"] is NSNull,
              task["reviewBlocked"] is NSNull, let changes = task["changes"] as? [String: Any],
              changes["truncated"] as? Bool == false, changes["diff"] is String, changes["files"] is [String],
              let stages = task["stages"] as? [[String: Any]] else { return nil }
        let candidates = stages.filter { $0["expected"] as? String == "review" }
        guard candidates.count == 1, let stage = candidates.first, stage["id"] is String,
              stage["reviewProvider"] is NSNull || stage["reviewProvider"] as? String == "manual" else { return nil }
        return (token, stage, changes)
    }

    @objc private func reviewStage() {
        guard let (token, stage, changes) = stageForm(), let id = stage["id"] as? String else { return }
        let alert = NSAlert()
        alert.messageText = "Manual review: \(id)"
        alert.informativeText = "Task: \(token.id) · Round \(token.round)\nWorktree: \(task?["path"] as? String ?? "—")"
        let preview = ((changes["files"] as? [String] ?? []).joined(separator: "\n"))
            + "\n" + (changes["diff"] as? String ?? "")
        let diff = NSTextField(wrappingLabelWithString: preview)
        diff.isSelectable = true
        let checked = NSButton(checkboxWithTitle: "I reviewed these exact changes", target: nil, action: nil)
        let reason = NSTextField(string: "")
        let hint = NSTextField(labelWithString: "")
        identifyControl(checked, "stage.checked")
        identifyControl(reason, "stage.reason")
        identifyControl(hint, "stage.readiness")
        reason.placeholderString = "Overall review reason"
        var rows: [NSControl] = [hint, diff, checked, reason]
        var fields: [ManualReviewInputGate.Item] = []
        for item in stage["acceptance"] as? [[String: Any]] ?? [] {
            guard let key = item["key"] as? String else { return }
            let label = NSTextField(wrappingLabelWithString: item["text"] as? String ?? key)
            let choice = NSPopUpButton()
            choice.addItems(withTitles: ["Choose a verdict"] + ManualReviewInputGate.verdicts)
            choice.setAccessibilityLabel("Verdict for acceptance item \(fields.count + 1)")
            let basis = NSTextField(string: "")
            basis.placeholderString = "Reason for this item"
            basis.setAccessibilityLabel("Reason for acceptance item \(fields.count + 1)")
            rows.append(contentsOf: [label, choice, basis])
            fields.append((key, choice, basis))
        }
        alert.accessoryView = ReviewFormScrollView(rows: rows, size: NSSize(width: 600, height: 355))
        let cancel = alert.addButton(withTitle: "Cancel")
        cancel.keyEquivalent = "\u{1b}"
        let back = alert.addButton(withTitle: "Send back")
        let pass = alert.addButton(withTitle: "Pass stage")
        identifyControl(back, "stage.send-back")
        identifyControl(pass, "stage.pass")
        // Keyboard focus/activation remains native, but Return must not approve.
        back.keyEquivalent = ""
        pass.keyEquivalent = ""
        let gate = ManualReviewInputGate(checked: checked, reason: reason, items: fields,
                                         hint: hint, back: back, pass: pass)
        alert.beginSheetModal(for: window) { [weak self, gate] response in
            guard let self, response == .alertSecondButtonReturn || response == .alertThirdButtonReturn else { return }
            guard let (current, currentStage, currentDelta) = self.stageForm(), current == token,
                  NSDictionary(dictionary: stage).isEqual(NSDictionary(dictionary: currentStage)),
                  NSDictionary(dictionary: changes).isEqual(NSDictionary(dictionary: currentDelta)) else {
                self.status.stringValue = "The stage or changes moved. Reopen the current review."
                return
            }
            let passed = response == .alertThirdButtonReturn
            guard let decision = gate.submission(passed: passed) else {
                self.status.stringValue = "Complete the review with a reason and all required verdicts."
                return
            }
            self.runTask(token, ["action": "manual", "stage": id, "stamp": token.stamp,
                                 "reason": decision.reason, "passed": passed, "items": decision.items])
        }
    }

    @objc private func prepareMergePreview() {
        guard mergePreviewButton.isEnabled, let token = taskBinding() else { return }
        runTask(token, ["action": "prepareMerge"])
    }

    // Discarding a preview does not write Git. It must remain possible when
    // strict mode is off or a truncated/unusable preview cannot be applied.
    private func discardablePreview() -> [String: Any]? {
        guard versionedTaskIsCurrent, let task, task["running"] is NSNull,
              let round = task["attempt"] as? Int, let form = task["merge"] as? [String: Any],
              form["attempt"] as? Int == round else { return nil }
        return form
    }

    @objc private func discardMerge() {
        guard let shown = discardablePreview(), let context = project, let id = selectedID else { return }
        let alert = NSAlert()
        alert.messageText = "Discard this integration preview?"
        alert.informativeText = "Task: \(id)\nThis closes the preview without changing Git or the project map."
        alert.addButton(withTitle: "Keep preview")
        identifyControl(alert.addButton(withTitle: "Discard preview"), "merge.discard")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self, context == self.project,
                  id == self.selectedID, let current = self.discardablePreview(),
                  NSDictionary(dictionary: shown).isEqual(NSDictionary(dictionary: current)) else { return }
            self.host?.send("cancelMerge")
        }
    }

    private func mergeForm() -> [String: Any]? {
        guard let token = taskBinding(), let task, task["running"] is NSNull,
              task["receipt"] as? Bool == true, let form = task["merge"] as? [String: Any],
              form["attempt"] as? Int == token.round, let files = form["files"] as? [String],
              ["target", "base", "snapshot"].allSatisfy({ nonempty(form[$0]) }) else { return nil }
        if let external = form["external"], !(external is NSNull) {
            guard let map = external as? [String: Any], map["truncated"] as? Bool == false,
                  nonempty(map["target"]), nonempty(map["diff"]) else { return nil }
        } else if files.isEmpty {
            return nil
        }
        return form
    }

    private func nonempty(_ value: Any?) -> Bool {
        guard let text = value as? String else { return false }
        return !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    @objc private func confirmMerge() {
        guard confirmMergeButton.isEnabled, let token = taskBinding(), let form = mergeForm(),
              let snapshot = form["snapshot"] as? String, let files = form["files"] as? [String] else { return }
        let external = form["external"] as? [String: Any]
        let alert = NSAlert()
        alert.messageText = "Confirm exact integration snapshot"
        alert.informativeText = "Task: \(token.id) · Round \(token.round)\nTarget: \(form["target"] ?? "")\nBase: \(form["base"] ?? "")\nSnapshot: \(snapshot)"
        let details = NSTextView(frame: NSRect(x: 0, y: 0, width: 515, height: 160))
        details.isEditable = false
        details.isVerticallyResizable = true
        details.autoresizingMask = [.width]
        details.textContainer?.widthTracksTextView = true
        details.string = files.isEmpty ? "No repository files; external map only." : files.joined(separator: "\n")
        if let external {
            details.string += "\n\nExternal map: \(external["target"] ?? "")\n\(external["diff"] ?? "")"
        }
        let scroll = NSScrollView(frame: NSRect(x: 0, y: 0, width: 515, height: 160))
        scroll.hasVerticalScroller = true
        scroll.documentView = details
        scroll.widthAnchor.constraint(equalToConstant: 515).isActive = true
        scroll.heightAnchor.constraint(equalToConstant: 160).isActive = true
        let message = NSTextField(string: "")
        identifyControl(message, "merge.message")
        message.placeholderString = "Commit message or map update note"
        let externalCheck = NSButton(checkboxWithTitle: "Also write the external map shown above",
                                     target: nil, action: nil)
        var controls: [NSView] = [scroll, message]
        if external != nil { controls.append(externalCheck) }
        let panel = NSStackView(views: controls)
        panel.orientation = .vertical
        panel.alignment = .leading
        panel.spacing = 10
        message.widthAnchor.constraint(equalTo: scroll.widthAnchor).isActive = true
        panel.frame = NSRect(origin: .zero, size: panel.fittingSize)
        alert.accessoryView = panel
        alert.addButton(withTitle: "Close")
        let apply = alert.addButton(withTitle: "Apply confirmed integration")
        identifyControl(apply, "merge.apply")
        let gate = ConfirmationInputGate(note: message, external: external != nil ? externalCheck : nil, apply: apply)
        // The controls keep their delegates/targets weak; retain the gate until dismissal.
        alert.beginSheetModal(for: window) { [weak self, gate] response in
            guard let self, response == .alertSecondButtonReturn, gate.isReady else { return }
            guard self.confirmMergeButton.isEnabled, token == self.taskBinding(), let current = self.mergeForm(),
                  NSDictionary(dictionary: form).isEqual(NSDictionary(dictionary: current)) else {
                self.status.stringValue = "The integration preview changed. Reopen it before confirming."
                return
            }
            let note = message.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
            let authorizedExternal = external != nil && externalCheck.state == .on
            guard !note.isEmpty, external == nil || authorizedExternal else {
                self.status.stringValue = "Enter a note and explicitly confirm any external map."
                return
            }
            self.runTask(token, ["action": "merge", "snapshot": snapshot, "message": note,
                                 "external": authorizedExternal])
        }
    }

    private struct RevertBinding: Equatable, Sendable {
        let project: ProjectBinding
        let id: String
        let worktree: String
        let round: Int
        let originalCommit: String
        let outcome: String
        let selection: Int
        let generation: Int
        let journal: UInt64?
    }

    private func revertBinding() -> RevertBinding? {
        // A landed task often has no current diff stamp. Bind the landed
        // outcome and selected task, not its obsolete integration form.
        guard strict, versionedTaskIsCurrent, !revertBusy, let project, let task,
              let id = task["id"] as? String, let worktree = task["path"] as? String, worktree.hasPrefix("/"),
              let round = task["attempt"] as? Int, let next = task["next"] as? String,
              task["running"] is NSNull, task["merge"] is NSNull,
              task["canPrepareRevert"] as? Bool == true, let outcome = task["outcome"] as? [String: Any],
              let kind = outcome["kind"] as? String,
              let commit = outcome["commit"] as? String, !commit.isEmpty else { return nil }
        // The host publishes "inspect", not "done", for a merge that
        // already landed but reported a final warning.
        let landed = next == "done" && ["merged", "external_map_applied"].contains(kind)
        guard landed || (next == "inspect" && kind == "merged_with_warning") else { return nil }
        let rows = (task["log"] as? [String: Any])?["rows"] as? [[String: Any]]
        return RevertBinding(project: project, id: id, worktree: worktree, round: round,
                             originalCommit: commit, outcome: kind, selection: selectionGeneration,
                             generation: revertGeneration,
                             journal: rows?.compactMap { $0["seq"] as? UInt64 }.max())
    }

    @objc private func prepareRevert() {
        guard window.attachedSheet == nil, task?["revert"] == nil, let shown = revertBinding() else { return }
        submitRevertAction(shown, ["action": "prepareRevert"])
    }

    private struct RevertDecision {
        let form: String
        let target: String
        let message: String
        let files: [String]
        let external: Bool

        init?(_ raw: [String: Any]) {
            guard raw["ready"] as? Bool == true, let form = raw["form"] as? String, !form.isEmpty,
                  let target = raw["target"] as? String, !target.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
                  let message = raw["message"] as? String, !message.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
                  let files = raw["files"] as? [String], let external = raw["external"] as? Bool,
                  external || !files.isEmpty else { return nil }
            self.form = form
            self.target = target
            self.message = message
            self.files = files
            self.external = external
        }
    }

    private func revertConflictDetails(_ raw: [String: Any]) -> String {
        let why = raw["why"] as? String
        var lines = [why.flatMap { $0.isEmpty ? nil : $0 } ?? "This revert preview is incomplete. Close it and prepare again."]
        for conflict in raw["conflicts"] as? [[String: Any]] ?? [] {
            if let path = conflict["file"] as? String { lines.append("\nConflict: " + path) }
            for commit in conflict["commits"] as? [[String: Any]] ?? [] {
                lines.append(["when", "subject"].compactMap { commit[$0] as? String }.joined(separator: " · "))
            }
        }
        return lines.joined(separator: "\n")
    }

    @objc private func reviewRevert() {
        guard window.attachedSheet == nil, let shown = revertBinding(),
              let raw = task?["revert"] as? [String: Any] else { return }
        let alert = NSAlert()
        let decision = RevertDecision(raw)
        alert.messageText = decision == nil ? "Revert unavailable" : "Review the prepared revert"
        alert.informativeText = "Task: \(shown.id) · Round \(shown.round)\nOriginal integration: \(shown.originalCommit)"
        let cancel = alert.addButton(withTitle: "Cancel preview")
        identifyControl(cancel, "revert.cancel")
        cancel.keyEquivalent = "\r"

        var rows: [NSControl] = []
        var confirm: NSButton?
        var reason: NSTextField?
        var external: NSButton?
        let evidence: NSTextField
        if let decision {
            var lines = ["Target branch: \(decision.target)",
                         "Prepared commit: \(decision.message)",
                         "Reverting uses a separate commit rather than rewriting the branch history. The reason is kept in the task journal."]
            if shown.outcome == "merged_with_warning" { lines.append("The original integration landed with a warning.") }
            if !decision.files.isEmpty { lines.append("Files returned to their earlier state:\n" + decision.files.joined(separator: "\n")) }
            if decision.external { lines.append("External map to restore: \(shown.project.map)") }
            evidence = NSTextField(wrappingLabelWithString: lines.joined(separator: "\n\n"))
            let field = NSTextField(string: "")
            field.placeholderString = "Reason for reverting this integration"
            identifyControl(field, "revert.reason")
            reason = field
            rows.append(field)
            if decision.external {
                let check = NSButton(checkboxWithTitle: "Also restore this external map", target: nil, action: nil)
                identifyControl(check, "revert.external")
                rows.append(check)
                external = check
            }
            let apply = alert.addButton(withTitle: "Apply revert")
            identifyControl(apply, "revert.apply")
            apply.keyEquivalent = ""
            confirm = apply
        } else {
            evidence = NSTextField(wrappingLabelWithString: revertConflictDetails(raw))
        }
        evidence.isSelectable = true
        identifyControl(evidence, "revert.evidence")
        rows.insert(evidence, at: 0)
        alert.accessoryView = ReviewFormScrollView(rows: rows, size: NSSize(width: 560, height: 255))
        let gate = confirm.flatMap { apply in
            reason.map { ConfirmationInputGate(note: $0, external: external, apply: apply) }
        }

        alert.beginSheetModal(for: window) { [weak self, gate, reason, external] response in
            guard let self else { return }
            guard shown == self.revertBinding(), let current = self.task?["revert"] as? [String: Any],
                  NSDictionary(dictionary: raw).isEqual(NSDictionary(dictionary: current)) else {
                self.status.stringValue = "The prepared revert changed. Review the current worktree again."
                return
            }
            if response != .alertSecondButtonReturn {
                self.submitRevertAction(shown, ["action": "cancelRevert"])
                return
            }
            guard gate?.isReady == true, let decision, let reason else { return }
            let why = reason.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !why.isEmpty, !decision.external || external?.state == .on else { return }
            self.submitRevertAction(shown, ["action": "revert", "form": decision.form, "message": why])
        }
    }

    private func submitRevertAction(_ shown: RevertBinding, _ action: [String: Any]) {
        guard shown == revertBinding(), let host else { return }
        revertGeneration += 1
        let generation = revertGeneration
        revertBusy = true
        sendTrackedLaunch(host, parameters: ["seen": ["task": shown.id, "attempt": shown.round] as [String: Any],
                                             "run": action]) { [weak self] error in
            guard let self, self.revertGeneration == generation else { return }
            self.revertBusy = false
            if let error, self.selectionGeneration == shown.selection { self.status.stringValue = error }
        }
    }

    private func runTask(_ token: TaskBinding, _ action: [String: Any]) {
        guard token == taskBinding(), let host else { return }
        sendTrackedLaunch(host, parameters: [
            "seen": ["task": token.id, "attempt": token.round] as [String: Any], "run": action,
        ])
    }

    private func sendTrackedLaunch(_ host: Host, method: String = "runTask", parameters: [String: Any],
                                   completion: (@MainActor @Sendable (String?) -> Void)? = nil) {
        // Keep reads unavailable while a decision is in flight, including
        // before its running/preview state reaches the UI. Returning from a
        // timeout cannot prove that a decision never began.
        let launch = pendingTaskLaunches.started()
        taskButtons()
        redrawIntegrationAdvice()
        host.send(method, parameters: parameters) { [weak self] error in
            DispatchQueue.main.async {
                guard let self, self.host === host else { return }
                self.pendingTaskLaunches.answered(launch, timedOut: error == Host.replyTimeout)
                completion?(error)
                // The reply just updates the launch fence. Recorded rows
                // come exclusively from the host task state.
                self.taskButtons()
                self.redrawIntegrationAdvice()
            }
        }
    }

    private struct AcceptanceProof: Equatable {
        let revision: String
        let snapshot: String

        var parameters: [String: String] { ["revision": revision, "snapshot": snapshot] }
    }

    private func acceptanceProof() -> AcceptanceProof? {
        guard let task = taskBinding(), let acceptance = self.task?["acceptance"] as? [String: Any],
              acceptance["rows"] is [[String: Any]], let proof = acceptance["proof"] as? [String: Any],
              let revision = proof["revision"] as? String, !revision.isEmpty,
              let snapshot = proof["snapshot"] as? String, snapshot == task.stamp else { return nil }
        return AcceptanceProof(revision: revision, snapshot: snapshot)
    }

    private var acceptanceEvidenceReady: Bool {
        guard let task, task["running"] is NSNull,
              let acceptance = task["acceptance"] as? [String: Any],
              acceptance["evidenceState"] as? String == "ready",
              let checks = task["redlines"] as? [String: Any],
              checks["state"] as? String == "ready",
              let rows = checks["rows"] as? [[String: Any]], !rows.isEmpty
        else { return false }
        return true
    }

    private func acceptanceRows() -> [[String: Any]] {
        let acceptance = task?["acceptance"] as? [String: Any]
        return acceptance?["rows"] as? [[String: Any]] ?? []
    }

    @objc private func reviewAcceptance() {
        guard acceptanceButton.isEnabled, let token = taskBinding(), let proof = acceptanceProof() else { return }
        let rows = acceptanceRows()
        var controls: [NSControl] = []
        var fields: [(String, NSTextField)] = []
        var keys = Set<String>()
        if rows.isEmpty {
            controls.append(NSTextField(wrappingLabelWithString:
                "No itemized acceptance criteria. The host still checks the required tests and worktree."))
        }
        for row in rows {
            guard let key = row["key"] as? String, !key.isEmpty, keys.insert(key).inserted,
                  let summary = row["text"] as? String, let state = row["status"] as? String else {
                status.stringValue = "The host returned invalid acceptance evidence."
                return
            }
            let stageEvidence = (row["stages"] as? [[String: Any]] ?? []).map { verdict in
                "  Recorded stage review · \(verdict["role"] ?? verdict["stage"] ?? "Stage") · \(verdict["verdict"] ?? "unknown"): \(verdict["reason"] ?? "")"
            }
            let content = (["\(key)  \(summary)  [\(state)]"] + stageEvidence).joined(separator: "\n")
            let label = NSTextField(wrappingLabelWithString: content)
            label.isSelectable = true
            controls.append(label)
            if state == "needs_reason" {
                let field = NSTextField(string: "")
                field.placeholderString = "Your reason for accepting this item"
                controls.append(field)
                fields.append((key, field))
            }
        }
        let alert = NSAlert()
        alert.messageText = "Review acceptance evidence"
        alert.informativeText = "Task: \(token.id) · Round \(token.round)\nWorktree: \(task?["path"] as? String ?? "—")\nThe host verifies this exact evidence again. This does not merge."
        alert.accessoryView = ReviewFormScrollView(rows: controls, size: NSSize(width: 540, height: 230))
        alert.addButton(withTitle: "Cancel")
        identifyControl(alert.addButton(withTitle: "Verify and prepare preview"), "accept.verify")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self else { return }
            guard self.acceptanceButton.isEnabled, token == self.taskBinding(),
                  proof == self.acceptanceProof(),
                  NSArray(array: rows).isEqual(NSArray(array: self.acceptanceRows())) else {
                self.status.stringValue = "Acceptance evidence changed. Review the current round first."
                return
            }
            let waivers = fields.map { key, field in
                ["key": key, "reason": field.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)]
            }
            guard waivers.allSatisfy({ !($0["reason"] ?? "").isEmpty }) else {
                self.status.stringValue = "Enter a reason for every required waiver before confirming."
                return
            }
            self.runTask(token, ["action": "accept", "prepare": true, "waivers": waivers,
                                 "proof": proof.parameters])
        }
    }

    @objc private func confirmReview() {
        guard confirmButton.isEnabled, let displayed = review,
              let token = displayed["revision"] as? String else { return }
        let alert = NSAlert()
        alert.messageText = "Create the reviewed task worktree?"
        let branch = displayed["branch"] as? String ?? "—"
        let base = displayed["base"] as? String ?? "—"
        alert.informativeText = "Target: \(branch)\nBase: \(base)\nReview: \(token)\nThe host will check this exact review again."
        alert.addButton(withTitle: "Cancel")
        identifyControl(alert.addButton(withTitle: "Confirm"), "dispatch.apply")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self else { return }
            guard self.confirmButton.isEnabled, self.review?["revision"] as? String == token else {
                self.status.stringValue = "The review changed. Read the current review before confirming."
                return
            }
            self.host?.send("freezeReview", parameters: ["revision": token])
        }
    }

    private func showReview(_ data: [String: Any]) {
        let header = [("Branch", "branch"), ("Base", "base"), ("Review revision", "revision")]
        let status: String
        if data["busy"] as? Bool == true { status = "Checking local permissions…" }
        else if data["passed"] as? Bool == true { status = "Local permissions check passed" }
        else { status = "Not approved for dispatch" }
        var lines = ["Dispatch review · " + status]
        for (label, key) in header {
            lines.append(label + ": " + (data[key] as? String ?? "—"))
        }
        for entry in data["entries"] as? [[String: Any]] ?? [] {
            lines.append("  " + (entry["step"] as? String ?? "—") + ": " + (entry["note"] as? String ?? ""))
        }
        for role in data["roles"] as? [[String: Any]] ?? [] {
            lines.append("\n" + (role["id"] as? String ?? "—") + "  " + (role["name"] as? String ?? ""))
            for key in ["steps", "files", "dependsOn", "tests"] {
                lines.append("  " + key + ": " + (role[key] as? [String] ?? []).joined(separator: ", "))
            }
            for key in ["setting", "acceptance", "reviewer", "prompt"] {
                if let value = role[key], !(value is NSNull) {
                    lines.append("  " + key + ": " + String(describing: value))
                }
            }
        }
        for problem in data["problems"] as? [String] ?? [] { lines.append("Blocked: " + problem) }
        for result in data["results"] as? [[String: Any]] ?? [] {
            if let text = result["text"] as? String { lines.append(text) }
            if let message = result["detail"] as? String { lines.append(message) }
        }
        let limits = DraftRunLimits(state: data["limits"] as? [String: Any])
        let actions = limits.actions.map { String($0) } ?? "unlimited"
        let minutes = limits.minutes.map { String($0) } ?? "unlimited"
        lines.append("Run limits: \(actions) actions · \(minutes) minutes")
        detail.string = lines.joined(separator: "\n")
    }

    private func loadSteps(for opened: ProjectBinding?) {
        mapReadGeneration += 1
        let generation = mapReadGeneration
        mapSteps = []
        mapProblem = nil
        mapLoading = opened != nil
        syncQueue()
        guard let opened else { return }
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let steps = try? StepIndex.read(opened)
            DispatchQueue.main.async {
                guard let self, self.project == opened, self.mapReadGeneration == generation else { return }
                self.mapLoading = false
                if let steps {
                    self.mapSteps = steps
                } else {
                    self.mapProblem = "Map steps could not be matched to the open revision. Reopen the map to retry."
                }
                self.syncQueue()
                self.advanceSmokeTest()
            }
        }
    }

    private func received(_ bytes: Data) {
        guard let msg = try? JSONSerialization.jsonObject(with: bytes) as? [String: Any] else { return }
        defer {
            syncTaskHistory()
            advanceSmokeTest()
        }
        if let error = msg["error"] as? String { status.stringValue = error }
        switch msg["event"] as? String {
        case "ready":
            hostReady = true
            reviewButtons()
            status.stringValue = "Connected · Coevon desktop preview"
            openLaunchProject()
        case "message":
            if let text = msg["text"] as? String { status.stringValue = text }
        case "navigate":
            // freeze_confirmed publishes review=nil, the new card and the opened
            // task before this event. Never guess the newest row (cards reorder).
            if msg["page"] as? String == "tasks" { selectDispatchedWorktree() }
        case "state":
            let data = msg["data"] as? [String: Any]
            switch msg["scope"] as? String {
            case "project":
                let old = project
                project = data.flatMap(ProjectBinding.init)
                title.stringValue = data?["name"] as? String ?? "No project open"
                title.toolTip = project.map { "Map: \($0.map)\nRepository: \($0.repository)" }
                if old?.repository != project?.repository || old?.map != project?.map {
                    draft = []
                    preparing = false
                    invalidateTaskSelection()
                    hostTask = nil
                    cards = []
                    refreshingTable = true
                    table.reloadData()
                    refreshingTable = false
                    detail.string = ""
                }
                if old != project {
                    if let queueSheet { window.endSheet(queueSheet.window) }
                    loadSteps(for: project)
                }
                reviewButtons()
            case "todos":
                draft = (data?["items"] as? [[String: Any]] ?? []).compactMap(QueueEntry.init)
                preparing = data?["preparing"] as? Bool == true
                reviewButtons()
                syncQueue()
            case "extensions":
                let enabled = data?["strict"] as? Bool == true
                if strict != enabled { savedTestsGeneration += 1 }
                strict = enabled
                reviewButtons()
            case "tasks":
                cards = data?["cards"] as? [[String: Any]] ?? []
                refreshingTable = true
                table.reloadData()
                if let id = selectedID,
                   let index = cards.firstIndex(where: { $0["id"] as? String == id }) {
                    table.selectRowIndexes(IndexSet(integer: index), byExtendingSelection: false)
                } else {
                    if selectedID != nil || openingSelection { invalidateTaskSelection() }
                    table.deselectAll(nil)
                    taskButtons()
                    if review == nil { detail.string = "" }
                }
                refreshingTable = false
                if review == nil { renderSelectedTask() }
                if let error = data?["error"] as? String { status.stringValue = error }
            case "review":
                let hadReview = review != nil
                if hadReview != (data != nil) { savedTestsGeneration += 1 }
                review = data
                reviewButtons()
                if let data { showReview(data) }
                else if hadReview {
                    // Cancelling should restore the unchanged selection. A
                    // successful dispatch will instead navigate to its new ID.
                    // Reopening the old ID here would race the host's new task.
                    renderSelectedTask()
                }
            case "task":
                if SavedTestsForm(hostTask) != SavedTestsForm(data) { savedTestsGeneration += 1 }
                hostTask = data
                renderSelectedTask()
            default: break
            }
        default: break
        }
    }

    private func invalidateTaskSelection() {
        // A vanished row supersedes its pending openTask. The old reply must
        // neither touch the new selection nor leave dispatch navigation blocked.
        selectionGeneration += 1
        openingSelection = false
        selectedID = nil
        task = nil
        currentChanges = nil
    }

    private func redrawIntegrationAdvice() {
        // These existing UI/transport boundaries can change while the host
        // deduplicates the task frame. Refresh the text of only this bound,
        // accepted task without changing the selection or requesting evidence.
        guard review == nil, !openingSelection, cardMatchesHostRound, let id = selectedID,
              id == selectedRowID, let task, id == task["id"] as? String, id == hostTask?["id"] as? String,
              task["receipt"] as? Bool == true,
              let next = task["next"] as? String, next == "merge" || next == "resolve" else { return }
        renderSelectedTask()
    }

    private func renderSelectedTask() {
        defer { syncTaskHistory() }
        guard review == nil else { return }
        guard !openingSelection, cardMatchesHostRound, let selectedID, selectedID == selectedRowID,
              let data = hostTask, selectedID == data["id"] as? String else {
            task = nil
            taskButtons()
            detail.string = ""
            return
        }
        task = data
        taskButtons()
        let rows = [("Task", data["id"]), ("Round", data["attempt"]),
                    ("Phase", data["phase"]), ("Worktree", data["path"]), ("Base commit", data["base"])]
        var lines: [String] = rows.compactMap { label, value in
            guard let value, !(value is NSNull) else { return nil }
            return "\(label): \(value)"
        }
        lines.append(contentsOf: HostScopeCheck.lines(in: data, isCurrent: selectionIsCurrent))
        for stage in data["stages"] as? [[String: Any]] ?? [] {
            lines.append("\n\(stage["id"] ?? "") • \(stage["state"] ?? "")")
            if let delivery = stage["delivery"] as? [String: Any] {
                if let note = delivery["note"] as? String { lines.append(note) }
                lines.append(contentsOf: delivery["files"] as? [String] ?? [])
            }
            if let verdict = stage["review"] as? [String: Any] {
                let passed = verdict["passed"] as? Bool == true
                lines.append("Review: " + (passed ? "passed" : "sent back") + " · \(verdict["reviewer"] ?? "—")")
                if let evidence = verdict["evidence"] as? String { lines.append(evidence) }
            }
        }
        if let log = data["log"] as? [String: Any], let rows = log["rows"] as? [[String: Any]] {
            for row in rows.suffix(40) {
                lines.append(["time", "title", "detail"].compactMap { row[$0] as? String }.joined(separator: " "))
            }
        }
        if let outcome = data["outcome"] as? [String: Any], let text = outcome["text"] as? String {
            lines.append("\nOutcome: " + text)
            if let commit = outcome["commit"] as? String {
                let label = outcome["kind"] as? String == "merge_reverted" ? "Original integration: " : "Commit: "
                lines.append(label + commit)
            }
            if let why = outcome["reason"] as? String, !why.isEmpty { lines.append(why) }
        }
        if data["executionBlocked"] is String {
            lines.append("\nAutomated stages disabled: strict host isolation is not verified.")
        }
        for stage in SavedTestStage.choices(in: data) {
            lines.append(contentsOf: stage.recorded(in: data))
        }
        for requirement in data["requirements"] as? [[String: Any]] ?? [] {
            if let goal = requirement["goal"] as? String { lines.append("\n" + goal) }
            lines.append(contentsOf: (requirement["items"] as? [String] ?? []).map { "  • " + $0 })
        }
        if let problem = data["acceptBlocked"] as? String {
            lines.append("\nAcceptance blocked: " + problem)
        } else if data["next"] as? String == "accept", acceptanceProof() == nil {
            lines.append("\nLoad the current changes before reviewing acceptance.")
        } else if data["next"] as? String == "accept", !acceptanceEvidenceReady {
            lines.append("\nCurrent acceptance checks are not ready. If they cannot be verified, refresh the worktree and load changes again.")
        }
        if let merge = data["merge"] as? [String: Any] {
            lines.append("\nVerified integration snapshot (review separately before applying)")
            for key in ["target", "base", "snapshot", "attempt", "files"] {
                if let value = merge[key] { lines.append("  \(key): \(value)") }
            }
            if let external = merge["external"] as? [String: Any] {
                lines.append("External map requires a separate confirmation.")
                if let diff = external["diff"] as? String { lines.append(diff) }
            }
            if mergeForm() == nil {
                lines.append("Cannot apply this preview. Load the current changes, or discard the preview.")
            }
        } else if strict, versionedTaskIsCurrent,
                  data["receipt"] as? Bool == true, data["merged"] as? Bool == false,
                  let next = data["next"] as? String, next == "merge" || next == "resolve",
                  data["running"] is NSNull, data["merge"] is NSNull,
                  data["revert"] == nil || data["revert"] is NSNull,
                  readingCurrent == nil, taskHistory == nil, !readingHistory, !pendingTaskLaunches.blocksRead {
            // A stored receipt is not current change evidence or an open form.
            // This is a description of the existing manual steps, not a request.
            lines.append("\nAcceptance receipt recorded. No integration preview is open.")
            lines.append(taskBinding() == nil
                         ? "Choose Load changes, then Prepare merge preview."
                         : "Choose Prepare merge preview to review the current snapshot.")
            lines.append("Nothing is applied until you separately review and confirm.")
        }
        if let raw = data["revert"] as? [String: Any] {
            if let decision = RevertDecision(raw) {
                lines.append("\nPrepared revert preview. No changes are applied until you confirm.")
                lines.append("Target: " + decision.target)
                lines.append(contentsOf: decision.files)
            } else {
                lines.append("\nRevert unavailable: " + revertConflictDetails(raw))
            }
        }
        if let changes = displayedCurrentChanges()?.changes {
            lines.append(changes.truncated ? "\nChange preview (truncated)" : "\nChange preview")
            lines.append(changes.diff)
        } else if data["changes"] is [String: Any] {
            // The host can keep a same-task historical payload through a refresh.
            // Without this selection's explicit current read, label no payload as live.
            lines.append("\nCurrent worktree changes are not verified. Use Load changes for a fresh read.")
        }
        let rendered = lines.joined(separator: "\n")
        if detail.string != rendered { detail.string = rendered }
    }

    private func selectDispatchedWorktree() {
        guard hostReady, !projectBusy, !openingSelection, project != nil, review == nil,
              let id = hostTask?["id"] as? String,
              let row = cards.firstIndex(where: { $0["id"] as? String == id }) else { return }
        selectionGeneration += 1
        refreshingTable = true
        selectedID = id
        table.selectRowIndexes(IndexSet(integer: row), byExtendingSelection: false)
        table.scrollRowToVisible(row)
        refreshingTable = false
        renderSelectedTask()
    }

    func numberOfRows(in tableView: NSTableView) -> Int { cards.count }

    func tableView(_ tableView: NSTableView, rowViewForRow row: Int) -> NSTableRowView? {
        guard cards.indices.contains(row), let id = cards[row]["id"] as? String else { return nil }
        let view = NSTableRowView(frame: .zero)
        identifyControl(view, "worktree.row." + id)
        return view
    }

    func tableView(_ tableView: NSTableView, viewFor column: NSTableColumn?, row: Int) -> NSView? {
        guard let key = column?.identifier.rawValue, cards.indices.contains(row) else { return nil }
        let card = cards[row]
        let id = card["id"] as? String ?? ""
        let value: String
        switch key {
        case "title": value = card["title"] as? String ?? id
        case "attempt": value = (card["attempt"] as? Int).map { String($0) } ?? "—"
        default: value = card[key] as? String ?? card["group"] as? String ?? "—"
        }
        let label = NSTextField(labelWithString: value)
        label.toolTip = id
        if key == "title" { identifyControl(label, "worktree.task." + id) }
        return label
    }

    func tableViewSelectionDidChange(_ notification: Notification) {
        guard !refreshingTable, review == nil else { return }
        selectionGeneration += 1
        let generation = selectionGeneration
        selectedID = selectedRowID
        openingSelection = selectedID != nil
        task = nil
        taskButtons()
        detail.string = ""
        guard let id = selectedID, let host else { return }
        // Wait for this request's acknowledgement. An older, already queued
        // A frame must not unlock actions while switching A → B → A.
        host.send("openTask", parameters: ["id": id]) { [weak self] error in
            DispatchQueue.main.async {
                guard let self, self.selectionGeneration == generation, self.selectedID == id else { return }
                self.openingSelection = false
                if let error {
                    self.hostTask = nil
                    self.status.stringValue = error
                }
                self.renderSelectedTask()
                self.advanceSmokeTest()
            }
        }
    }


    // Only the bundled smoke launcher supplies an isolated settings/task directory.
    // The smoke path never checks or freezes a dispatch and never starts an agent.
    private enum SmokePhase: String {
        case connection, openingMap, adding, excluding, closingQueue, reviewing, cancelling
    }
    private var smokePhase: SmokePhase?
    private var smokeRoot: String?

    private func armSmokeTest() {
        guard CommandLine.arguments.dropFirst().contains("--smoke") else { return }
        let environment = ProcessInfo.processInfo.environment
        guard CommandLine.arguments.dropFirst().elementsEqual(["--smoke"]),
              let root = environment["COEVON_APPKIT_SMOKE_ROOT"],
              root.hasPrefix("/"), root != "/",
              environment["ARCHMAP_DESKTOP_STATE"] == root + "/state/workspace.json",
              environment["ARCHMAP_TASK_ROOT"] == root + "/tasks",
              environment["ARCHMAP_ACTIVITY_ROOT"] == root + "/activity",
              environment["ARCHMAP_DATA_DIR"] == root + "/data",
              environment["ARCHMAP_LEGACY_DATA_DIR"] == root + "/legacy" else {
            failSmokeTest("missing isolated fixture environment")
        }
        smokeRoot = root
        smokePhase = .connection
        DispatchQueue.main.asyncAfter(deadline: .now() + .seconds(25)) { [weak self] in
            guard let self, let phase = self.smokePhase else { return }
            self.failSmokeTest("timed out during \(phase.rawValue): \(self.status.stringValue)")
        }
    }

    private func failSmokeTest(_ problem: String) -> Never {
        FileHandle.standardError.write(Data(("COEVON_APPKIT_SMOKE_FAILED: " + problem + "\n").utf8))
        host?.close()
        exit(EXIT_FAILURE)
    }

    private func advanceSmokeTest() {
        guard let phase = smokePhase, let root = smokeRoot else { return }
        switch phase {
        case .connection:
            guard hostReady, strict, openButton.isEnabled else { return }
            guard window.isVisible, window.windowNumber > 0, !reviewButton.isEnabled else {
                failSmokeTest("AppKit window or fresh-project controls did not appear")
            }
            smokePhase = .openingMap
            requestProject(root + "/汇总 map.json", repository: root + "/源 fixture")
        case .openingMap:
            guard let project, !projectBusy, !mapLoading else { return }
            guard project.map == root + "/汇总 map.json", project.repository == root + "/源 fixture",
                  title.stringValue == "AppKit dispatch fixture", draft.isEmpty, cards.isEmpty,
                  Set(mapSteps.map(\.id)) == Set(["A1", "A2"]), queueButton.isEnabled, !reviewButton.isEnabled else {
                failSmokeTest("project, worktree list, or map revision did not match the fixture")
            }
            smokePhase = .adding
            queueButton.performClick(nil)
            guard let sheet = queueSheet, window.attachedSheet === sheet.window,
                  sheet.exerciseAdd(["A1", "A2"]) else { failSmokeTest("native queue could not add its two map steps") }
        case .adding:
            guard !draftBusy, draft.count == 2 else { return }
            guard draft.allSatisfy(\.checked), let sheet = queueSheet else {
                failSmokeTest("the host did not return two checked entries")
            }
            smokePhase = .excluding
            guard sheet.exerciseExclude("A2") else { failSmokeTest("native queue could not exclude A2") }
        case .excluding:
            guard !draftBusy, draft.filter(\.checked).map(\.step) == ["A1"], let sheet = queueSheet else { return }
            smokePhase = .closingQueue
            window.endSheet(sheet.window)
        case .closingQueue:
            guard queueSheet == nil, window.attachedSheet == nil, reviewButton.isEnabled else { return }
            smokePhase = .reviewing
            reviewButton.performClick(nil)
        case .reviewing:
            guard let review else { return }
            let included = (review["entries"] as? [[String: Any]])?.compactMap { $0["step"] as? String }
            guard included == ["A1"], review["revision"] is String, !confirmButton.isEnabled,
                  closeReviewButton.isEnabled else { failSmokeTest("review did not preserve the selected subset and confirmation gate") }
            smokePhase = .cancelling
            closeReviewButton.performClick(nil)
        case .cancelling:
            guard review == nil else { return }
            guard cards.isEmpty, draft.filter(\.checked).map(\.step) == ["A1"] else {
                failSmokeTest("cancelling review changed the draft or created a task")
            }
            smokePhase = nil
            FileHandle.standardOutput.write(Data("COEVON_APPKIT_SMOKE_OK native window, actual host, explicit repository, checked-only dispatch and cancelled review\n".utf8))
            NSApplication.shared.terminate(nil)
        }
    }


    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
    func applicationWillTerminate(_ notification: Notification) { host?.close() }
}

@main
private enum CoevonApp {
    @MainActor
    static func main() {
        let app = NSApplication.shared
        let desktop = Desktop()
        app.delegate = desktop
        app.setActivationPolicy(.regular)
        app.activate(ignoringOtherApps: true)
        // NSApplication does not own its delegate strongly. Keep it alive until the app exits.
        withExtendedLifetime(desktop) { app.run() }
    }
}
