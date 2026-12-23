import AppKit
import CryptoKit
import Foundation

/// Stable native control identity for accessibility clients. Never dispatch by
/// a visible (localized, and potentially duplicate) task name.
@MainActor
func identifyControl(_ view: NSView, _ id: String) {
    view.identifier = NSUserInterfaceItemIdentifier(id)
    view.setAccessibilityIdentifier(id)
}

struct ProjectBinding: Equatable, Sendable {
    let map: String
    let repository: String
    let revision: String

    init?(_ state: [String: Any]) {
        guard let map = state["map"] as? String, map.hasPrefix("/"),
              let repository = state["repo"] as? String, repository.hasPrefix("/"),
              let revision = state["revision"] as? String, !revision.isEmpty else { return nil }
        self.map = map
        self.repository = repository
        self.revision = revision
    }
}

struct MappedStep: Decodable, Equatable, Sendable {
    let id: String
    let title: String
    var stage: String = ""

    private enum CodingKeys: String, CodingKey {
        case id, title
    }
}

enum StepIndex {
    private struct Document: Decodable {
        struct Stage: Decodable {
            let id: String
            let name: String?
            let nodes: [MappedStep]
        }
        let stages: [Stage]
    }

    enum ReadError: Error {
        case exceedsDisplayLimit, stale, duplicateID
    }

    static func read(_ project: ProjectBinding) throws -> [MappedStep] {
        let limit = 24 * 1024 * 1024
        // The host validated the document and canonicalized this path. Use the same opaque
        // revision so a newer on-disk title cannot be presented as part of the open snapshot.
        let file = try FileHandle(forReadingFrom: URL(fileURLWithPath: project.map))
        defer { try? file.close() }
        var data = Data()
        while let chunk = try file.read(upToCount: min(1_048_576, limit - data.count + 1)), !chunk.isEmpty {
            data.append(chunk)
            guard data.count <= limit else { throw ReadError.exceedsDisplayLimit }
        }
        var hash = SHA256()
        hash.update(data: Data(project.map.utf8))
        hash.update(data: Data([0]))
        hash.update(data: data)
        let actual = hash.finalize().map { String(format: "%02x", $0) }.joined()
        guard actual == project.revision else { throw ReadError.stale }
        let document = try JSONDecoder().decode(Document.self, from: data)
        var ids = Set<String>()
        var result: [MappedStep] = []
        for stage in document.stages {
            for var step in stage.nodes {
                guard !step.id.isEmpty, ids.insert(step.id).inserted else { throw ReadError.duplicateID }
                step.stage = stage.name.flatMap { $0.isEmpty ? nil : $0 } ?? stage.id
                result.append(step)
            }
        }
        return result
    }
}

struct QueueEntry: Equatable {
    let key: String
    let step: String
    let title: String
    let note: String
    let checked: Bool
    let editable: Bool
    let roles: [String]
    let targets: [String]
    let mapWork: Bool

    init?(_ state: [String: Any]) {
        guard let key = state["key"] as? String, !key.isEmpty,
              let step = state["step"] as? String, let checked = state["checked"] as? Bool else { return nil }
        self.key = key
        self.step = step
        self.title = state["title"] as? String ?? step
        self.note = state["note"] as? String ?? ""
        self.checked = checked
        self.editable = state["editable"] as? Bool == true
        self.roles = state["roles"] as? [String] ?? []
        self.targets = state["targets"] as? [String] ?? []
        self.mapWork = state["map"] is [String: Any]
    }

}

struct DraftRunLimits: Equatable {
    let actions: UInt32?
    let minutes: UInt32?

    init(state: [String: Any]?) {
        actions = state?["actions"] as? UInt32
        minutes = state?["minutes"] as? UInt32
    }

    init?(actions: String, minutes: String) {
        func number(_ input: String) -> UInt32? {
            let text = input.trimmingCharacters(in: .whitespacesAndNewlines)
            // Do not silently clamp, parse floating point or accept a zero limit.
            guard text.utf8.allSatisfy({ (48...57).contains($0) }),
                  let value = UInt32(text), value > 0 else { return nil }
            return value
        }
        self.actions = number(actions)
        self.minutes = number(minutes)
        if !actions.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty && self.actions == nil { return nil }
        if !minutes.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty && self.minutes == nil { return nil }
    }

    var parameters: [String: Any] {
        var values: [String: Any] = [:]
        if let actions { values["actions"] = actions }
        if let minutes { values["minutes"] = minutes }
        return values
    }
}

/// A native sheet for editing the host's project-local dispatch queue. The view never
/// infers a task or mutates Git; its actions quote exact step IDs or stable to-do keys.
@MainActor
final class DispatchQueueSheet: NSObject, NSTableViewDataSource, NSTableViewDelegate, NSSearchFieldDelegate {
    enum Action {
        case add([String])
        case check(QueueEntry)
        case note(QueueEntry, String)
    }

    let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 760, height: 465),
                          styleMask: [.titled], backing: .buffered, defer: false)
    private let mapTable = NSTableView()
    private let queueTable = NSTableView()
    private let search = NSSearchField()
    private let note = NSTextField(string: "")
    private let status = NSTextField(wrappingLabelWithString: "")
    private var map: [MappedStep] = []
    private var filtered: [MappedStep] = []
    private var queue: [QueueEntry] = []
    private var covered = Set<String>()
    private var mayEdit = false
    private var reloading = false
    private var loadingMap = false
    private var mapProblem: String?
    private let submit: (Action) -> Void
    private let dismiss: () -> Void

    private lazy var add = NSButton(title: "Add selected steps", target: self, action: #selector(addSelection))
    private lazy var toggle = NSButton(title: "Include in dispatch", target: self, action: #selector(toggleEntry))
    private lazy var saveNote = NSButton(title: "Save note", target: self, action: #selector(updateNote))
    private lazy var done = NSButton(title: "Done", target: self, action: #selector(closeSheet))

    init(submit: @escaping (Action) -> Void, dismiss: @escaping () -> Void) {
        self.submit = submit
        self.dismiss = dismiss
        super.init()
        window.title = "Dispatch queue"
        window.isReleasedWhenClosed = false
        for (view, id) in [(mapTable as NSView, "dispatch.steps"), (queueTable, "dispatch.entries"),
                           (add, "dispatch.add"), (toggle, "dispatch.toggle"), (done, "dispatch.done")] {
            identifyControl(view, id)
        }
        search.delegate = self
        search.placeholderString = "Find a step or stage"
        note.placeholderString = "Note for the selected queue entry"
        let mapList = table(mapTable, heading: "Map step")
        let queueList = table(queueTable, heading: "Dispatch queue")
        mapTable.allowsMultipleSelection = true

        let left = NSStackView(views: [search, mapList, add])
        let right = NSStackView(views: [queueList, toggle, note, saveNote])
        let root = NSStackView(views: [
            NSTextField(wrappingLabelWithString: "Select map steps on the left. Only included queue entries enter the dispatch review."),
            NSStackView(views: [left, right]), status, done,
        ])
        for stack in [left, right, root] {
            stack.orientation = .vertical
            stack.alignment = .leading
            stack.spacing = 8
        }
        let body = NSView()
        root.translatesAutoresizingMaskIntoConstraints = false
        body.addSubview(root)
        window.contentView = body
        NSLayoutConstraint.activate([
            root.topAnchor.constraint(equalTo: body.topAnchor, constant: 16),
            root.leadingAnchor.constraint(equalTo: body.leadingAnchor, constant: 16),
            root.trailingAnchor.constraint(equalTo: body.trailingAnchor, constant: -16),
            root.bottomAnchor.constraint(lessThanOrEqualTo: body.bottomAnchor, constant: -16),
            left.widthAnchor.constraint(equalTo: right.widthAnchor),
            mapList.widthAnchor.constraint(equalTo: left.widthAnchor),
            queueList.widthAnchor.constraint(equalTo: right.widthAnchor),
            mapList.heightAnchor.constraint(equalToConstant: 220),
            queueList.heightAnchor.constraint(equalToConstant: 220),
            search.widthAnchor.constraint(equalTo: left.widthAnchor),
            note.widthAnchor.constraint(equalTo: right.widthAnchor),
            status.widthAnchor.constraint(equalTo: root.widthAnchor),
        ])
        updateControls()
    }

    private func table(_ view: NSTableView, heading: String) -> NSScrollView {
        let column = NSTableColumn(identifier: NSUserInterfaceItemIdentifier("title"))
        column.title = heading
        column.width = 340
        view.addTableColumn(column)
        view.dataSource = self
        view.delegate = self
        let scroll = NSScrollView()
        scroll.documentView = view
        scroll.hasVerticalScroller = true
        scroll.borderType = .bezelBorder
        return scroll
    }

    func show(steps: [MappedStep], entries: [QueueEntry], editable: Bool,
              loading: Bool, problem: String?, requestError: String?) {
        let stepIDs = Set(selectedSteps().map(\.id))
        let previous = selectedEntry()
        reloading = true
        let mapChanged = steps != map
        let queueChanged = entries != queue
        map = steps
        if mapChanged { filterSteps(retaining: stepIDs) }
        queue = entries
        covered = Set(entries.filter { !$0.mapWork }.flatMap { [$0.step] + $0.targets })
        if queueChanged {
            queueTable.reloadData()
            if let key = previous?.key, let row = queue.firstIndex(where: { $0.key == key }) {
                queueTable.selectRowIndexes(IndexSet(integer: row), byExtendingSelection: false)
            } else {
                queueTable.deselectAll(nil)
            }
            if previous != selectedEntry() { note.stringValue = selectedEntry()?.note ?? "" }
        }
        reloading = false
        mayEdit = editable
        loadingMap = loading
        mapProblem = problem
        updateControls()
        if let requestError { status.stringValue = requestError }
    }

    private func filterSteps(retaining ids: Set<String>) {
        let text = search.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
        filtered = text.isEmpty ? map : map.filter {
            [$0.id, $0.title, $0.stage].contains { $0.localizedCaseInsensitiveContains(text) }
        }
        mapTable.reloadData()
        let selected = IndexSet(filtered.indices.filter { ids.contains(filtered[$0].id) })
        mapTable.selectRowIndexes(selected, byExtendingSelection: false)
    }

    private func selectedSteps() -> [MappedStep] {
        mapTable.selectedRowIndexes.compactMap { filtered.indices.contains($0) ? filtered[$0] : nil }
    }

    private func selectedEntry() -> QueueEntry? {
        let row = queueTable.selectedRow
        return queue.indices.contains(row) ? queue[row] : nil
    }

    private func updateControls() {
        let checked = queue.filter(\.checked).count
        let hint: String
        if loadingMap { hint = "Reading the open map…" }
        else if let mapProblem { hint = mapProblem }
        else if map.isEmpty { hint = "No map steps to add." }
        else { hint = "\(filtered.count) map steps • \(checked) of \(queue.count) queue entries included" }
        status.stringValue = hint
        add.isEnabled = mayEdit && selectedSteps().contains { !covered.contains($0.id) }
        toggle.isEnabled = mayEdit && selectedEntry() != nil
        toggle.title = selectedEntry()?.checked == true ? "Leave out of dispatch" : "Include in dispatch"
        note.isEnabled = mayEdit && selectedEntry()?.editable == true
        saveNote.isEnabled = note.isEnabled
    }

    @objc private func addSelection() {
        guard add.isEnabled else { return }
        submit(.add(selectedSteps().map(\.id).filter { !covered.contains($0) }))
    }

    @objc private func toggleEntry() {
        guard toggle.isEnabled, let entry = selectedEntry() else { return }
        submit(.check(entry))
    }

    @objc private func updateNote() {
        guard saveNote.isEnabled, let entry = selectedEntry(), entry.editable else { return }
        let value = note.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)
        guard value != entry.note else { return }
        submit(.note(entry, value))
    }

    @objc private func closeSheet() { dismiss() }

    func numberOfRows(in tableView: NSTableView) -> Int {
        tableView === mapTable ? filtered.count : queue.count
    }

    func tableView(_ tableView: NSTableView, viewFor column: NSTableColumn?, row: Int) -> NSView? {
        let text: String
        let tip: String?
        if tableView === mapTable {
            guard filtered.indices.contains(row) else { return nil }
            let step = filtered[row]
            text = "\(step.id)  \(step.title)"
            tip = step.stage
        } else {
            guard queue.indices.contains(row) else { return nil }
            let entry = queue[row]
            text = "\(entry.checked ? "✓" : "○")  \(entry.step)  \(entry.title)"
            tip = (entry.roles + [entry.note]).filter { !$0.isEmpty }.joined(separator: "\n")
        }
        let label = NSTextField(labelWithString: text)
        label.lineBreakMode = .byTruncatingTail
        label.toolTip = tip
        return label
    }

    func tableViewSelectionDidChange(_ notification: Notification) {
        guard !reloading else { return }
        if (notification.object as? NSTableView) === queueTable { note.stringValue = selectedEntry()?.note ?? "" }
        updateControls()
    }

    func controlTextDidChange(_ notification: Notification) {
        guard (notification.object as? NSSearchField) === search else { return }
        reloading = true
        filterSteps(retaining: Set(selectedSteps().map(\.id)))
        reloading = false
        updateControls()
    }

    // The bundled-AppKit smoke test selects rows and invokes the same buttons as a person.
    func exerciseAdd(_ steps: [String]) -> Bool {
        let rows = filtered.indices.filter { steps.contains(filtered[$0].id) }
        guard rows.count == steps.count else { return false }
        mapTable.selectRowIndexes(IndexSet(rows), byExtendingSelection: false)
        guard add.isEnabled else { return false }
        add.performClick(nil)
        return true
    }

    func exerciseExclude(_ step: String) -> Bool {
        guard let row = queue.firstIndex(where: { $0.step == step && $0.checked }) else { return false }
        queueTable.selectRowIndexes(IndexSet(integer: row), byExtendingSelection: false)
        guard toggle.isEnabled else { return false }
        toggle.performClick(nil)
        return true
    }
}
