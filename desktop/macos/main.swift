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

    func send(_ method: String, parameters: [String: String] = [:]) {
        queue.async { [self] in
            guard ready, !closed else { return }
            sequence += 1
            let id = sequence
            do {
                var line = try JSONSerialization.data(withJSONObject: [
                    "id": id, "method": method, "params": parameters,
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
    private lazy var openButton = NSButton(title: "Open project map…", target: self,
                                           action: #selector(openProject))
    private lazy var refreshButton = NSButton(title: "Refresh worktrees", target: self,
                                              action: #selector(refresh))

    func applicationDidFinishLaunching(_ notification: Notification) {
        window.title = "Coevon"
        window.center()
        openButton.isEnabled = false
        refreshButton.isEnabled = false
        let toolbar = NSStackView(views: [openButton, refreshButton])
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
        let root = NSStackView(views: [toolbar, status, title, panes])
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
                DispatchQueue.main.async { self?.status.stringValue = problem }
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

    private func received(_ bytes: Data) {
        guard let msg = try? JSONSerialization.jsonObject(with: bytes) as? [String: Any] else { return }
        if let error = msg["error"] as? String { status.stringValue = error }
        switch msg["event"] as? String {
        case "ready":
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
            case "tasks":
                cards = data?["cards"] as? [[String: Any]] ?? []
                refreshingTable = true
                table.reloadData()
                if let id = selectedID,
                   let index = cards.firstIndex(where: { $0["id"] as? String == id }) {
                    table.selectRowIndexes(IndexSet(integer: index), byExtendingSelection: false)
                } else {
                    selectedID = nil
                    detail.string = ""
                }
                refreshingTable = false
                if let error = data?["error"] as? String { status.stringValue = error }
            case "task":
                guard let data, let id = data["id"] as? String, selectedID == id else { return }
                let rows = [("Task", data["id"]), ("Round", data["attempt"]),
                            ("Phase", data["phase"]), ("Worktree", data["path"]), ("Base commit", data["base"])]
                var lines: [String] = rows.compactMap { label, value in
                    guard let value, !(value is NSNull) else { return nil }
                    return "\(label): \(value)"
                }
                for requirement in data["requirements"] as? [[String: Any]] ?? [] {
                    if let goal = requirement["goal"] as? String { lines.append("\n" + goal) }
                    lines.append(contentsOf: (requirement["items"] as? [String] ?? []).map { "  • " + $0 })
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
        guard !refreshingTable else { return }
        let row = table.selectedRow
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
