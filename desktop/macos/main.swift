import AppKit
import Foundation

/// Native diagnostic window. Decisions are deliberately left to the shared coevon-host.
private final class Host: @unchecked Sendable {
    private let process = Process()
    private let input = Pipe()
    private let output = Pipe()
    private let queue = DispatchQueue(label: "coevon.desktop.host.lines")
    private var ready = false
    private var closed = false
    private var sequence = 0
    private var incoming = Data()
    private var pending = Set<Int>()
    private let onState: @Sendable (Data) -> Void
    private let onError: @Sendable (String) -> Void

    init(url: URL, onState: @escaping @Sendable (Data) -> Void,
         onError: @escaping @Sendable (String) -> Void) throws {
        self.onState = onState
        self.onError = onError
        process.executableURL = url
        process.standardInput = input
        process.standardOutput = output
        process.terminationHandler = { [weak self] _ in
            guard let self else { return }
            self.queue.async { [self] in fail("Coevon host disconnected.") }
        }
        try process.run()
        output.fileHandleForReading.readabilityHandler = { [weak self] handle in
            let chunk = handle.availableData
            if chunk.isEmpty { handle.readabilityHandler = nil }
            guard let self else { return }
            self.queue.async { [self] in
                if chunk.isEmpty { fail("Coevon host disconnected.") }
                else { consume(chunk) }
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
            if let id = value["id"] as? Int, pending.remove(id) == nil { continue }
            onState(line)
        }
    }

    func send(_ method: String, parameters: [String: Any] = [:]) {
        guard let encoded = try? JSONSerialization.data(withJSONObject: parameters) else {
            onError("Could not encode request to Coevon host.")
            return
        }
        queue.async { [self] in
            guard ready, !closed else { return }
            sequence += 1
            let id = sequence
            do {
                let params = try JSONSerialization.jsonObject(with: encoded)
                var line = try JSONSerialization.data(withJSONObject: [
                    "id": id, "method": method, "params": params,
                ])
                line.append(10)
                try input.fileHandleForWriting.write(contentsOf: line)
                pending.insert(id)
                queue.asyncAfter(deadline: .now() + .seconds(90)) { [weak self] in
                    guard let self, self.pending.remove(id) != nil else { return }
                    self.onError("Coevon host did not answer in time.")
                }
            } catch {
                fail("Could not send request to Coevon host.")
            }
        }
    }

    private func fail(_ reason: String) {
        guard !closed else { return }
        shutdown()
        onError(reason)
    }

    private func shutdown() {
        closed = true
        pending.removeAll()
        output.fileHandleForReading.readabilityHandler = nil
        try? input.fileHandleForWriting.close()
    }

    func close() { queue.sync { if !closed { shutdown() } } }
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
    private var refreshingTable = false
    private var host: Host?
    private var hostReady = false
    private var projectOpen = false
    private var review: [String: Any]?
    private var task: [String: Any]?
    private struct TaskBinding: Equatable {
        let id: String
        let round: Int
        let stamp: String
    }
    private lazy var runStageButton = NSButton(title: "Start next stage…", target: self, action: #selector(runStage))
    private lazy var readTestsButton = NSButton(title: "Read next-stage tests", target: self, action: #selector(readTests))
    private lazy var diffButton = NSButton(title: "Load changes", target: self, action: #selector(loadChanges))
    private lazy var manualButton = NSButton(title: "Review stage…", target: self, action: #selector(reviewStage))
    private lazy var stopButton = NSButton(title: "Stop stage…", target: self, action: #selector(stopStage))
    private lazy var acceptanceButton = NSButton(title: "Review acceptance…", target: self,
                                                 action: #selector(reviewAcceptance))
    private lazy var mergePreviewButton = NSButton(title: "Prepare merge preview…", target: self,
                                                   action: #selector(prepareMergePreview))
    private lazy var confirmMergeButton = NSButton(title: "Confirm integration…", target: self,
                                                   action: #selector(confirmMerge))
    private lazy var openButton = NSButton(title: "Open project map…", target: self,
                                           action: #selector(openProject))
    private lazy var refreshButton = NSButton(title: "Refresh worktrees", target: self,
                                              action: #selector(refresh))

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
        window.center()
        openButton.isEnabled = false
        refreshButton.isEnabled = false
        let toolbar = NSStackView(views: [openButton, refreshButton, reviewButton, editReviewButton, checkButton, confirmButton, closeReviewButton])
        reviewButtons()
        for (key, label, width) in [("title", "Task", 220.0), ("phase", "Phase", 105.0)] {
            let col = NSTableColumn(identifier: NSUserInterfaceItemIdentifier(key))
            col.title = label
            col.width = width
            table.addTableColumn(col)
        }
        table.dataSource = self
        table.delegate = self
        detail.isEditable = false
        detail.font = .monospacedSystemFont(ofSize: 12, weight: .regular)
        let list = NSScrollView()
        list.documentView = table
        list.hasVerticalScroller = true
        let right = NSScrollView()
        right.documentView = detail
        right.hasVerticalScroller = true
        detail.autoresizingMask = [.width]
        detail.isVerticallyResizable = true
        detail.textContainer?.widthTracksTextView = true
        let panes = NSSplitView()
        panes.isVertical = true
        panes.dividerStyle = .thin
        panes.addArrangedSubview(list)
        panes.addArrangedSubview(right)
        let decisions = NSStackView(views: [runStageButton, readTestsButton, diffButton, manualButton, stopButton, acceptanceButton, mergePreviewButton, confirmMergeButton])
        let root = NSStackView(views: [toolbar, decisions, status, title, panes])
        root.orientation = .vertical
        root.alignment = .leading
        root.spacing = 12
        root.edgeInsets = NSEdgeInsets(top: 16, left: 16, bottom: 16, right: 16)
        window.contentView = root
        panes.widthAnchor.constraint(equalTo: root.widthAnchor, constant: -32).isActive = true
        panes.setPosition(340, ofDividerAt: 0)
        window.makeKeyAndOrderFront(nil)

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
                    if problem != "Coevon host did not answer in time." {
                        self.hostReady = false
                        self.openButton.isEnabled = false
                        self.refreshButton.isEnabled = false
                        self.reviewButtons()
                    }
                }
            })
        } catch {
            status.stringValue = "Could not start the packaged Coevon host."
        }
    }

    @objc private func openProject() {
        let picker = NSOpenPanel()
        picker.canChooseDirectories = false
        picker.allowsMultipleSelection = false
        guard picker.runModal() == .OK, let path = picker.url?.path else { return }
        host?.send("openProject", parameters: ["map": path])
    }

    @objc private func refresh() { host?.send("refreshTasks") }
    @objc private func prepareReview() { host?.send("prepareReview") }
    @objc private func checkReview() { host?.send("checkReview") }
    @objc private func closeReview() { host?.send("closeReview") }

    private func reviewButtons() {
        let ready = hostReady && review?["ready"] as? Bool == true && review?["busy"] as? Bool != true
        reviewButton.isEnabled = hostReady && projectOpen && review == nil
        editReviewButton.isEnabled = hostReady && review?["busy"] as? Bool != true
            && review?["revision"] is String
            && !((review?["roles"] as? [[String: Any]]) ?? []).isEmpty
        checkButton.isEnabled = ready
        confirmButton.isEnabled = ready && review?["passed"] as? Bool == true
            && review?["revision"] is String
        closeReviewButton.isEnabled = hostReady && review != nil
        table.isEnabled = hostReady && review == nil
        taskButtons()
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

    private func taskBinding() -> TaskBinding? {
        guard hostReady, review == nil, let task,
              let id = task["id"] as? String, id == selectedID,
              let round = task["attempt"] as? Int,
              let stamp = task["stamp"] as? String, !stamp.isEmpty else { return nil }
        return TaskBinding(id: id, round: round, stamp: stamp)
    }

    private func taskButtons() {
        let available = taskBinding() != nil && task?["running"] as? [String: Any] == nil
            && task?["merge"] as? [String: Any] == nil
        acceptanceButton.isEnabled = available && task?["next"] as? String == "accept"
            && task?["acceptBlocked"] as? String == nil
        let next = task?["next"] as? String
        mergePreviewButton.isEnabled = available && (next == "merge" || next == "resolve")
        confirmMergeButton.isEnabled = mergeForm() != nil
        diffButton.isEnabled = hostReady && review == nil && task != nil && task?["running"] is NSNull
        manualButton.isEnabled = stageForm() != nil
        stopButton.isEnabled = stopBinding() != nil
        runStageButton.isEnabled = stageRequest(execution: true) != nil
        readTestsButton.isEnabled = stageRequest(execution: false) != nil
    }

    private struct StageRequest: Equatable {
        let id: String
        let round: Int
        let stage: String
        let action: String
        let expected: String
    }

    private func stageRequest(execution: Bool) -> StageRequest? {
        guard hostReady, review == nil, let task, let id = task["id"] as? String, id == selectedID,
              let round = task["attempt"] as? Int, task["running"] is NSNull,
              let target = task["suggested"] as? String,
              let stage = (task["stages"] as? [[String: Any]])?.first(where: { $0["id"] as? String == target }) else { return nil }
        if !execution {
            guard let tests = stage["requiredTests"] as? [String], !tests.isEmpty else { return nil }
            return StageRequest(id: id, round: round, stage: target, action: "tests", expected: "")
        }
        guard task["executionBlocked"] is NSNull else { return nil }
        let kind = stage["expected"] as? String
        if kind == "start", stage["startBlocked"] is NSNull {
            return StageRequest(id: id, round: round, stage: target, action: "implement", expected: "start")
        }
        if kind == "review", task["reviewBlocked"] is NSNull,
           let provider = stage["reviewProvider"] as? String, provider != "manual" {
            return StageRequest(id: id, round: round, stage: target, action: "review", expected: "review")
        }
        return nil
    }

    private func sendStageRequest(_ request: StageRequest) {
        var run = ["action": request.action, "stage": request.stage]
        if !request.expected.isEmpty { run["expected"] = request.expected }
        host?.send("runTask", parameters: ["seen": ["task": request.id, "attempt": request.round] as [String: Any],
                                           "run": run])
    }

    @objc private func readTests() {
        if let request = stageRequest(execution: false) { sendStageRequest(request) }
    }

    @objc private func runStage() {
        guard let request = stageRequest(execution: true) else { return }
        let alert = NSAlert()
        alert.messageText = "Start \(request.expected) for \(request.stage), round \(request.round)?"
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Start")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self, request == self.stageRequest(execution: true) else { return }
            self.sendStageRequest(request)
        }
    }

    @objc private func loadChanges() {
        if diffButton.isEnabled { host?.send("taskDiff") }
    }

    private struct StopBinding: Equatable {
        let task: String
        let round: Int
        let stage: String
        let started: UInt64
    }

    private func stopBinding() -> StopBinding? {
        guard hostReady, review == nil, let task, let id = task["id"] as? String, id == selectedID,
              let round = task["attempt"] as? Int, let run = task["running"] as? [String: Any],
              run["id"] as? String == id, run["stoppable"] as? Bool == true, run["stopping"] as? Bool == false,
              let stage = run["stage"] as? String, let started = run["startedAt"] as? UInt64 else { return nil }
        return StopBinding(task: id, round: round, stage: stage, started: started)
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

    private func stageForm() -> (TaskBinding, [String: Any], [String: Any])? {
        guard let token = taskBinding(), let task, task["running"] is NSNull,
              task["reviewBlocked"] is NSNull, let changes = task["changes"] as? [String: Any],
              changes["truncated"] as? Bool == false, let stages = task["stages"] as? [[String: Any]] else { return nil }
        let candidates = stages.filter { $0["expected"] as? String == "review" }
        guard candidates.count == 1, let stage = candidates.first, stage["id"] is String,
              stage["reviewProvider"] is NSNull || stage["reviewProvider"] as? String == "manual" else { return nil }
        return (token, stage, changes)
    }

    @objc private func reviewStage() {
        guard let (token, stage, changes) = stageForm(), let id = stage["id"] as? String else { return }
        let alert = NSAlert()
        alert.messageText = "Manual review: \(id)"
        let preview = ((changes["files"] as? [String] ?? []).joined(separator: "\n"))
            + "\n" + (changes["diff"] as? String ?? "")
        let stack = NSStackView()
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 8
        let diff = NSTextField(wrappingLabelWithString: preview)
        diff.isSelectable = true
        let checked = NSButton(checkboxWithTitle: "I reviewed these exact changes", target: nil, action: nil)
        let reason = NSTextField(string: "")
        reason.placeholderString = "Overall review reason"
        for view in [diff as NSView, checked, reason] { stack.addArrangedSubview(view) }
        let verdicts = ["passed", "failed", "not_applicable", "unverifiable"]
        var fields: [(String, NSPopUpButton, NSTextField)] = []
        for item in stage["acceptance"] as? [[String: Any]] ?? [] {
            guard let key = item["key"] as? String else { return }
            let label = NSTextField(wrappingLabelWithString: item["text"] as? String ?? key)
            let choice = NSPopUpButton()
            choice.addItems(withTitles: ["Choose a verdict"] + verdicts)
            let basis = NSTextField(string: "")
            basis.placeholderString = "Reason for this item"
            for view in [label as NSView, choice, basis] { stack.addArrangedSubview(view) }
            fields.append((key, choice, basis))
        }
        let scroll = NSScrollView(frame: NSRect(x: 0, y: 0, width: 600, height: 355))
        scroll.hasVerticalScroller = true
        let content = NSView()
        scroll.documentView = content
        stack.translatesAutoresizingMaskIntoConstraints = false
        content.addSubview(stack)
        NSLayoutConstraint.activate([
            content.widthAnchor.constraint(equalTo: scroll.contentView.widthAnchor),
            stack.topAnchor.constraint(equalTo: content.topAnchor, constant: 8),
            stack.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 8),
            stack.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -8),
            stack.bottomAnchor.constraint(equalTo: content.bottomAnchor, constant: -8),
            diff.widthAnchor.constraint(equalTo: stack.widthAnchor),
            reason.widthAnchor.constraint(equalTo: stack.widthAnchor),
        ])
        for (_, _, basis) in fields { basis.widthAnchor.constraint(equalTo: stack.widthAnchor).isActive = true }
        alert.accessoryView = scroll
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Send back")
        alert.addButton(withTitle: "Pass stage")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self, response == .alertSecondButtonReturn || response == .alertThirdButtonReturn else { return }
            guard let (current, currentStage, currentDelta) = self.stageForm(), current == token,
                  NSDictionary(dictionary: stage).isEqual(NSDictionary(dictionary: currentStage)),
                  NSDictionary(dictionary: changes).isEqual(NSDictionary(dictionary: currentDelta)) else {
                self.status.stringValue = "The stage or changes moved. Reopen the current review."
                return
            }
            let passed = response == .alertThirdButtonReturn
            let why = reason.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
            var items: [[String: String]] = []
            for (key, choice, basis) in fields {
                let index = choice.indexOfSelectedItem - 1
                let note = basis.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
                guard verdicts.indices.contains(index), !note.isEmpty, !passed || verdicts[index] != "failed" else {
                    self.status.stringValue = "Every item needs a verdict and reason. Failed items cannot pass."
                    return
                }
                items.append(["key": key, "verdict": verdicts[index], "reason": note])
            }
            guard checked.state == .on, !why.isEmpty else {
                self.status.stringValue = "Confirm the changes and enter a review reason."
                return
            }
            self.runTask(token, ["action": "manual", "stage": id, "stamp": token.stamp,
                                 "reason": why, "passed": passed, "items": items])
        }
    }

    @objc private func prepareMergePreview() {
        guard mergePreviewButton.isEnabled, let token = taskBinding() else { return }
        runTask(token, ["action": "prepareMerge"])
    }

    private func mergeForm() -> [String: Any]? {
        guard let token = taskBinding(), let task, task["running"] as? [String: Any] == nil,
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
        alert.informativeText = "Target: \(form["target"] ?? "")\nBase: \(form["base"] ?? "")\nSnapshot: \(snapshot)"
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
        alert.addButton(withTitle: "Apply confirmed integration")
        alert.addButton(withTitle: "Discard preview")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self, response == .alertSecondButtonReturn || response == .alertThirdButtonReturn else { return }
            guard self.confirmMergeButton.isEnabled, token == self.taskBinding(), let current = self.mergeForm(),
                  NSDictionary(dictionary: form).isEqual(NSDictionary(dictionary: current)) else {
                self.status.stringValue = "The integration preview changed. Reopen it before confirming."
                return
            }
            if response == .alertThirdButtonReturn {
                self.host?.send("cancelMerge")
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

    private func runTask(_ token: TaskBinding, _ action: [String: Any]) {
        guard token == taskBinding() else { return }
        host?.send("runTask", parameters: [
            "seen": ["task": token.id, "attempt": token.round] as [String: Any], "run": action,
        ])
    }

    private func acceptanceRows() -> [[String: Any]] {
        let acceptance = task?["acceptance"] as? [String: Any]
        return acceptance?["rows"] as? [[String: Any]] ?? []
    }

    @objc private func reviewAcceptance() {
        guard acceptanceButton.isEnabled, let token = taskBinding() else { return }
        let rows = acceptanceRows()
        let stack = NSStackView()
        stack.orientation = .vertical
        stack.alignment = .leading
        stack.spacing = 8
        var fields: [(String, NSTextField)] = []
        var uniqueKeys = Set<String>()
        for row in rows {
            let key = row["key"] as? String ?? ""
            let summary = row["text"] as? String ?? ""
            let state = row["status"] as? String ?? "—"
            let label = NSTextField(wrappingLabelWithString: "\(key)  \(summary)  [\(state)]")
            label.isSelectable = true
            stack.addArrangedSubview(label)
            label.widthAnchor.constraint(equalTo: stack.widthAnchor).isActive = true
            if state == "needs_reason" {
                guard !key.isEmpty, uniqueKeys.insert(key).inserted else {
                    status.stringValue = "The host returned invalid acceptance evidence."
                    return
                }
                let field = NSTextField(string: "")
                field.placeholderString = "Your reason for accepting this item"
                stack.addArrangedSubview(field)
                field.widthAnchor.constraint(equalTo: stack.widthAnchor).isActive = true
                fields.append((key, field))
            }
        }
        let scroll = NSScrollView(frame: NSRect(x: 0, y: 0, width: 540, height: 230))
        scroll.hasVerticalScroller = true
        let content = NSView()
        scroll.documentView = content
        stack.translatesAutoresizingMaskIntoConstraints = false
        content.addSubview(stack)
        NSLayoutConstraint.activate([
            content.widthAnchor.constraint(equalTo: scroll.contentView.widthAnchor),
            stack.topAnchor.constraint(equalTo: content.topAnchor, constant: 8),
            stack.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 8),
            stack.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -8),
            stack.bottomAnchor.constraint(equalTo: content.bottomAnchor, constant: -8),
        ])
        let alert = NSAlert()
        alert.messageText = "Review acceptance evidence"
        alert.informativeText = "The host verifies this exact task round again. This does not merge."
        alert.accessoryView = scroll
        alert.addButton(withTitle: "Cancel")
        alert.addButton(withTitle: "Verify and prepare preview")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertSecondButtonReturn, let self else { return }
            guard self.acceptanceButton.isEnabled, token == self.taskBinding(),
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
            self.runTask(token, ["action": "accept", "prepare": true, "waivers": waivers])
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
        alert.addButton(withTitle: "Confirm")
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
        var lines = ["Dispatch review • host-verified"]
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
        if let limits = data["limits"], !(limits is NSNull) {
            lines.append("Limits: " + String(describing: limits))
        }
        detail.string = lines.joined(separator: "\n")
    }

    private func received(_ bytes: Data) {
        guard let msg = try? JSONSerialization.jsonObject(with: bytes) as? [String: Any] else { return }
        if let error = msg["error"] as? String { status.stringValue = error }
        switch msg["event"] as? String {
        case "ready":
            hostReady = true
            reviewButtons()
            openButton.isEnabled = true
            refreshButton.isEnabled = true
            status.stringValue = "Connected • desktop preview • project and task inspection"
        case "message":
            if let text = msg["text"] as? String { status.stringValue = text }
        case "state":
            let data = msg["data"] as? [String: Any]
            switch msg["scope"] as? String {
            case "project":
                title.stringValue = data?["name"] as? String ?? "No project open"
                projectOpen = data != nil
                reviewButtons()
            case "tasks":
                cards = data?["cards"] as? [[String: Any]] ?? []
                refreshingTable = true
                table.reloadData()
                if let id = selectedID,
                   let index = cards.firstIndex(where: { $0["id"] as? String == id }) {
                    table.selectRowIndexes(IndexSet(integer: index), byExtendingSelection: false)
                } else {
                    selectedID = nil
                    task = nil
                    taskButtons()
                    detail.string = ""
                }
                refreshingTable = false
                if let error = data?["error"] as? String { status.stringValue = error }
            case "review":
                let hadReview = review != nil
                review = data
                reviewButtons()
                if let data { showReview(data) }
                else if hadReview {
                    detail.string = ""
                    if let selectedID { host?.send("openTask", parameters: ["id": selectedID]) }
                }
            case "task":
                if data == nil {
                    task = nil
                    taskButtons()
                }
                guard review == nil, let data, let id = data["id"] as? String, selectedID == id else { return }
                task = data
                taskButtons()
                let rows = [("Task", data["id"]), ("Round", data["attempt"]),
                            ("Phase", data["phase"]), ("Worktree", data["path"]), ("Base commit", data["base"])]
                var lines: [String] = rows.compactMap { label, value in
                    guard let value, !(value is NSNull) else { return nil }
                    return "\(label): \(value)"
                }
                for stage in data["stages"] as? [[String: Any]] ?? [] {
                    lines.append("\n\(stage["id"] ?? "") • \(stage["state"] ?? "")")
                    if let delivery = stage["delivery"] as? [String: Any] {
                        if let note = delivery["note"] as? String { lines.append(note) }
                        lines.append(contentsOf: delivery["files"] as? [String] ?? [])
                    }
                }
                if let log = data["log"] as? [String: Any], let rows = log["rows"] as? [[String: Any]] {
                    for row in rows.suffix(40) {
                        lines.append(["time", "title", "detail"].compactMap { row[$0] as? String }.joined(separator: " "))
                    }
                }
                if data["executionBlocked"] is String {
                    lines.append("\nAutomated stages disabled: strict host isolation is not verified.")
                }
                for (stage, reports) in (data["tests"] as? [String: [[String: Any]]] ?? [:]).sorted(by: { $0.key < $1.key }) {
                    lines.append("\nRecorded tests · \(stage) (last read)")
                    for item in reports { lines.append("\(item["name"] ?? ""): \(item["status"] ?? "") \(item["detail"] ?? "")") }
                }
                for requirement in data["requirements"] as? [[String: Any]] ?? [] {
                    if let goal = requirement["goal"] as? String { lines.append("\n" + goal) }
                    lines.append(contentsOf: (requirement["items"] as? [String] ?? []).map { "  • " + $0 })
                }
                if let problem = data["acceptBlocked"] as? String {
                    lines.append("\nAcceptance blocked: " + problem)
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
                }
                if let changes = data["changes"] as? [String: Any], let diff = changes["diff"] as? String {
                    let truncated = changes["truncated"] as? Bool ?? false
                    lines.append(truncated ? "\nChange preview (truncated)" : "\nChange preview")
                    lines.append(diff)
                }
                detail.string = lines.joined(separator: "\n")
            default: break
            }
        default: break
        }
    }

    func numberOfRows(in tableView: NSTableView) -> Int { cards.count }

    func tableView(_ tableView: NSTableView, viewFor column: NSTableColumn?, row: Int) -> NSView? {
        guard let key = column?.identifier.rawValue, cards.indices.contains(row) else { return nil }
        return NSTextField(labelWithString: cards[row][key] as? String ?? "—")
    }

    func tableViewSelectionDidChange(_ notification: Notification) {
        guard !refreshingTable, review == nil else { return }
        let row = table.selectedRow
        task = nil
        taskButtons()
        detail.string = ""
        selectedID = cards.indices.contains(row) ? cards[row]["id"] as? String : nil
        if let selectedID { host?.send("openTask", parameters: ["id": selectedID]) }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
    func applicationWillTerminate(_ notification: Notification) { host?.close() }
}

let app = NSApplication.shared
private let desktop = Desktop()
app.delegate = desktop
app.setActivationPolicy(.regular)
app.activate(ignoringOtherApps: true)
app.run()
