import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

/// The path without `.` and `..`, made absolute, whether or not anything is there.
public func fullPath(_ path: String) -> String {
    let path = path.hasPrefix("/") ? path : FileManager.default.currentDirectoryPath + "/" + path
    var out: [Substring] = []
    for part in path.split(separator: "/") where part != "." {
        if part == ".." { _ = out.popLast() } else { out.append(part) }
    }
    return "/" + out.joined(separator: "/")
}
public func samePath(_ a: String, _ b: String) -> Bool {
    if a.isEmpty || b.isEmpty { return false }
    let (a, b) = (fullPath(a), fullPath(b))
    if a == b { return true }
    // The engine resolves links before it says where a project is; the person may have picked it through one.
    func real(_ p: String) -> String? {
        guard let r = realpath(p, nil) else { return nil }
        defer { free(r) }
        return String(cString: r)
    }
    guard let x = real(a), let y = real(b) else { return false }
    return x == y
}
public func fileName(_ path: String) -> String {
    path.split(separator: "/").last.map(String.init) ?? path
}
/// The folder something is in.
public func parent(_ path: String) -> String {
    guard let cut = path.lastIndex(of: "/") else { return "" }
    return cut == path.startIndex ? "/" : String(path[..<cut])
}
public func isFile(_ path: String) -> Bool {
    var folder: ObjCBool = false
    return FileManager.default.fileExists(atPath: path, isDirectory: &folder) && !folder.boolValue
}
public func isFolder(_ path: String) -> Bool {
    var folder: ObjCBool = false
    return FileManager.default.fileExists(atPath: path, isDirectory: &folder) && folder.boolValue
}
public func readJSON(_ path: String) -> JSON? {
    FileManager.default.contents(atPath: path).flatMap { JSON(parsing: $0) }
}

// MARK: - What this window remembers

/// Its own size and choices, and for each map the selection, page, panes and the note being written. The to-do list, dispatch
/// choices, conversations and recent projects belong to the background service, beside whose own state this is kept.
public let stateFolder: URL = {
    let env = ProcessInfo.processInfo.environment
    if let file = env["ARCHMAP_DESKTOP_STATE"], file.hasPrefix("/") {
        return URL(fileURLWithPath: parent(file)).appendingPathComponent("window")
    }
    let home = env["HOME"].flatMap { $0.hasPrefix("/") ? $0 : nil } ?? NSTemporaryDirectory()
    return URL(fileURLWithPath: home).appendingPathComponent("Library/Application Support/Coevon/window")
}()

/// Written beside and moved into place, so a full disk never leaves half a file.
private func write(_ file: URL, _ value: JSON) {
    try? FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
    try? Data(value.description.utf8).write(to: file, options: .atomic)
}

public struct SavedTest: Record {
    /// A required test's command as the person last saved it.
    public var program = ""
    public var args: [String] = []
    public var timeout = 0
    public init() {}
    public init(_ json: JSON) {
        program = json.at("program")
        args = json.at("args")
        timeout = json.at("timeout")
    }
    public init(program: String, args: [String], timeout: Int) { (self.program, self.args, self.timeout) = (program, args, timeout) }
}

public enum StateSaveError: Error { case conflict, unavailable }

public struct MapState: Equatable {
    public var sel: [String] = []
    public var view = "guide"
    public var action = "optimize"
    public var goals: [String] = []
    public var note = ""
    public var details = true
    public var paneWidth = 400.0
    public var allEdges = false
    public var overview = false
    public var tests = Ordered<SavedTest>()
    public init() {}

    static func file(_ map: String) -> URL {
        let name = sha1(Array(fullPath(map).utf8)).prefix(8).map { String(format: "%02x", $0) }.joined()
        return stateFolder.appendingPathComponent("maps/\(name).json")
    }
    public init(map: String) {
        self.init(value: readJSON(Self.file(map).path) ?? .null)
    }
    private init(value f: JSON) {
        guard f.object != nil else { return }
        sel = f.at("sel")
        let page = f["view"].word
        if !page.isEmpty {
            view = ["guide", "flow", "graph", "modules", "todo", "tasks", "changes", "team"].contains(page) ? page : "graph"
        }
        if !f["action"].word.isEmpty { action = f["action"].word }
        goals = f.at("goals")
        note = f["note"].word
        details = f["details"].bool ?? true
        if let w = f["pane_width"].number, (340...640).contains(w) { paneWidth = w }
        allEdges = f.at("all_edges")
        overview = f.at("overview")
        tests = f.at("tests")
    }
    private var snapshot: JSON {
        let tests = Ordered(
            tests.map { ($0.key, ["program": JSON($0.value.program), "args": JSON($0.value.args), "timeout": .int($0.value.timeout)] as JSON) })
        return [
            "sel": JSON(sel), "view": JSON(view), "action": JSON(action), "goals": JSON(goals), "note": JSON(note),
            "details": .bool(details), "pane_width": .double(paneWidth), "all_edges": .bool(allEdges), "overview": .bool(overview),
            "tests": .object(tests),
        ]
    }

    // An order and its target travel together. Test commands are independent.
    func merged(over file: JSON, since saved: MapState) throws -> JSON {
        guard var fields = file.object else { throw StateSaveError.unavailable }
        var disk = MapState(value: file)
        func edited(_ a: MapState, _ b: MapState) -> Bool {
            a.action != b.action || a.goals != b.goals || a.note != b.note
        }
        let theirs = edited(disk, saved)
        if edited(self, saved) {
            if theirs && (edited(self, disk) || sel != disk.sel) { throw StateSaveError.conflict }
            (disk.action, disk.goals, disk.note, disk.sel) = (action, goals, note, sel)
        } else if !theirs && sel != saved.sel {
            disk.sel = sel
        }
        if view != saved.view { disk.view = view }
        if details != saved.details { disk.details = details }
        if paneWidth != saved.paneWidth { disk.paneWidth = paneWidth }
        if allEdges != saved.allEdges { disk.allEdges = allEdges }
        if overview != saved.overview { disk.overview = overview }
        for name in saved.tests.keys + tests.keys {
            let original = saved.tests[name], local = tests[name], current = disk.tests[name]
            if local == original || local == current { continue }
            guard original == current else { throw StateSaveError.conflict }
            disk.tests[name] = local
        }
        if let known = disk.snapshot.object {
            for (key, value) in known { fields[key] = value }
        }
        return .object(fields)
    }

    public func save(map: String, since saved: inout MapState) throws {
        try save(to: Self.file(map), since: &saved)
    }

    func save(to file: URL, since saved: inout MapState) throws {
        if self == saved && FileManager.default.fileExists(atPath: file.path) { return }
        try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        // Lock a stable sibling, since the JSON itself is replaced atomically.
        let fd = open(file.deletingPathExtension().appendingPathExtension("lock").path, O_RDWR | O_CREAT, 0o600)
        guard fd >= 0 else { throw StateSaveError.unavailable }
        defer { _ = close(fd) }
        guard lockf(fd, F_TLOCK, 0) == 0 else { throw StateSaveError.unavailable }
        let output: JSON
        do {
            let bytes = try Data(contentsOf: file)
            guard let raw = JSON(parsing: bytes) else { throw StateSaveError.unavailable }
            output = try merged(over: raw, since: saved)
        } catch let error as CocoaError where error.code == .fileReadNoSuchFile {
            output = snapshot
        }
        try Data(output.description.utf8).write(to: file, options: .atomic)
        saved = self
    }
}

public struct WindowState {
    public var width: Int
    public var height: Int
    public var maximized: Bool
    public var theme: String
    /// "on" or "reduced" is the person's choice for this program; anything else follows the system.
    public var motion: String
    public var requirements: Bool
    public var assembly: String?
    public var language: String
    public var mapLanguage: String
    /// Tips already seen.
    public var tips: [String]

    private static let file = stateFolder.appendingPathComponent("window.json")
    public init() {
        let f = readJSON(Self.file.path) ?? .null
        width = min(8000, max(400, f["w"].int ?? 1360))
        height = min(6000, max(320, f["h"].int ?? 860))
        maximized = f.at("max")
        theme = f["theme"].word
        motion = f["motion"].word
        requirements = f["requirements"].bool ?? true
        assembly = f.at("assembly")
        language = f["language"].word
        let savedMapLanguage = f["mapLanguage"].word
        mapLanguage = Words.languages.first { $0.code == savedMapLanguage }?.code ?? "auto"
        tips = f.at("tips")
    }
    public func save() {
        write(
            Self.file,
            [
                "w": .int(width), "h": .int(height), "max": .bool(maximized), "theme": JSON(theme), "motion": JSON(motion),
                "requirements": .bool(requirements), "assembly": JSON(assembly), "language": JSON(language),
                "mapLanguage": JSON(mapLanguage), "tips": JSON(tips),
            ])
    }
}

/// Names the file kept for a map, as earlier versions of this window named it.
func sha1(_ message: [UInt8]) -> [UInt8] {
    var h: [UInt32] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0]
    var m = message + [0x80]
    while m.count % 64 != 56 { m.append(0) }
    let bits = UInt64(message.count) * 8
    m += (0..<8).map { UInt8(truncatingIfNeeded: bits >> (56 - 8 * $0)) }
    func turn(_ x: UInt32, _ n: UInt32) -> UInt32 { x << n | x >> (32 - n) }
    for block in stride(from: 0, to: m.count, by: 64) {
        var w = (0..<16).map { i in (0..<4).reduce(UInt32(0)) { $0 << 8 | UInt32(m[block + i * 4 + $1]) } }
        for i in 16..<80 { w.append(turn(w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16], 1)) }
        var (a, b, c, d, e) = (h[0], h[1], h[2], h[3], h[4])
        for i in 0..<80 {
            let (f, k): (UInt32, UInt32) =
                switch i {
                case ..<20: (b & c | ~b & d, 0x5A82_7999)
                case ..<40: (b ^ c ^ d, 0x6ED9_EBA1)
                case ..<60: (b & c | b & d | c & d, 0x8F1B_BCDC)
                default: (b ^ c ^ d, 0xCA62_C1D6)
                }
            let t = turn(a, 5) &+ f &+ e &+ k &+ w[i]
            (e, d, c, b, a) = (d, c, turn(b, 30), a, t)
        }
        for (i, v) in [a, b, c, d, e].enumerated() { h[i] = h[i] &+ v }
    }
    return h.flatMap { v in (0..<4).map { UInt8(truncatingIfNeeded: v >> (24 - 8 * $0)) } }
}

// MARK: - The sample

/// A small shop with orders, payments and refunds, for looking around before opening a project of one's own.
public enum Sample {
    private static let files = [
        ("src/orders.py", "def create(data):\n    return data\n\n\ndef total(items):\n    return sum(items)\n"),
        ("src/payments.py", "def pay(order):\n    return order\n\n\ndef settle():\n    return True\n"),
        ("src/refunds.py", "def request(order):\n    return order\n\n\ndef status(refund):\n    return refund\n"),
        ("src/notify.py", "def send(user, text):\n    return text\n"),
        ("web/refund_page.py", "def render(status):\n    return f'<p>{status}</p>'\n"),
    ]
    /// Where the sample's map is kept in each language.
    public static var folder = URL(fileURLWithPath: "/")
    /// Writes the sample afresh in the window's own folder and returns its map.
    public static func write() throws -> String {
        let root = stateFolder.appendingPathComponent("sample/shop")
        if isFolder(root.path) { try FileManager.default.removeItem(at: root) }
        let map = try String(contentsOf: folder.appendingPathComponent(Words.current == "zh-CN" ? "zh.json" : "en.json"), encoding: .utf8)
        for (path, text) in files + [("docs/arch-map.json", map)] {
            let file = root.appendingPathComponent(path)
            try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
            try text.write(to: file, atomically: true, encoding: .utf8)
        }
        return root.appendingPathComponent("docs/arch-map.json").path
    }
}
