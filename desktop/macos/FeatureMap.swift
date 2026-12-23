import Foundation
import CoreFoundation
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

// This is a preview of one explicitly selected, projected path, not an
// alternate index or a way to run a repository program.
enum SourcePreview {
    static func text(repo: String, file: String, around line: Int) throws -> String {
        let parts = file.split(separator: "/", omittingEmptySubsequences: false)
        func unavailable() -> DesktopError {
            .message("No bounded UTF-8 source preview is available for \(file).")
        }
        guard repo.hasPrefix("/"), !file.contains(":"), !file.contains("\\"), !file.contains("\0"),
              parts.allSatisfy({ !$0.isEmpty && $0 != "." && $0 != ".." && $0.lowercased() != ".git" }) else {
            throw unavailable()
        }
        let flags = O_RDONLY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK
        var fd = repo.withCString { open($0, flags | O_DIRECTORY) }
        guard fd >= 0 else { throw unavailable() }
        defer { _ = close(fd) }
        for (i, part) in parts.enumerated() {
            let next = String(part).withCString { openat(fd, $0, flags | (i == parts.count - 1 ? 0 : O_DIRECTORY)) }
            guard next >= 0 else { throw unavailable() }
            _ = close(fd)
            fd = next
        }
        var info = stat()
        let limit = 1024 * 1024
        guard fstat(fd, &info) == 0, info.st_mode & mode_t(S_IFMT) == mode_t(S_IFREG),
              info.st_nlink == 1, info.st_size >= 0, info.st_size <= limit else { throw unavailable() }
        let reader = FileHandle(fileDescriptor: fd, closeOnDealloc: false)
        var data = Data()
        while data.count <= limit, let bytes = try reader.read(upToCount: min(64 * 1024, limit + 1 - data.count)), !bytes.isEmpty {
            data.append(bytes)
        }
        guard data.count <= limit, !data.contains(0), let raw = String(data: data, encoding: .utf8) else { throw unavailable() }
        let normalized = raw.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
        let rows = normalized.split(separator: "\n", omittingEmptySubsequences: false)
        let first = min(max(line, 1), max(rows.count, 1))
        let start = max(first - 40, 1)
        let excerpt = rows.dropFirst(start - 1).prefix(200).enumerated()
            .map { "\(start + $0.offset)  \($0.element)" }
            .joined(separator: "\n")
        let partial = start != 1 || start + 199 < rows.count
        return "\(file)\(partial ? " · excerpt" : "")\n\(excerpt)"
    }
}

enum DesktopError: LocalizedError {
    case message(String)
    var errorDescription: String? {
        switch self { case .message(let text): return text }
    }
}

struct ProjectBinding: Decodable, Equatable {
    let map: String
    let repo: String
    let revision: String

    var wire: [String: Any] { ["map": map, "repo": repo, "revision": revision] }

    static func sameLocation(_ a: String, _ b: String) -> Bool {
        guard a.hasPrefix("/"), b.hasPrefix("/") else { return false }
        return URL(fileURLWithPath: a).resolvingSymlinksInPath().path
            == URL(fileURLWithPath: b).resolvingSymlinksInPath().path
    }
}

// createMap's answer and its state notifications are independent. Nothing becomes
// the active project until this request, its selected source, and the opened map agree.
final class FirstMapIntake {
    struct Reply: Decodable {
        var asked: Int? = nil
        var opened: Bool? = nil
        var repo: String? = nil
    }
    struct Frame: Decodable {
        let asked: Int
        let state: String
        var repo: String? = nil
        var source: String? = nil
        var map: String? = nil
        var opened: Bool? = nil
        var aside: Bool? = nil
        var stage: String? = nil
        var problem: String? = nil
    }
    enum Disposition: Equatable {
        case available, empty, retained

        static func permitsChanges(hostEmpty: Bool?, explicitlyReadOnly: Bool) -> Bool {
            // Empty Host maps may still contain editable-looking package modules.
            hostEmpty == false && !explicitlyReadOnly
        }
    }
    enum Outcome: Equatable {
        case waiting
        case open(ProjectBinding, String, Disposition)
        case closed(String)
    }
    enum Wait: Equatable {
        case scan, stop, binding

        var detail: String {
            switch self {
            case .scan: return "The local service has not reported a draft result yet."
            case .stop: return "The local service has not confirmed the stop."
            case .binding: return "The local service has not confirmed the matching opened map."
            }
        }
    }

    let source: String
    var reply: Reply?
    var project: ProjectBinding?
    var name: String?
    var hostEmpty: Bool?
    var stopRequested = false, stopSent = false
    private(set) var recovery: Wait?
    private var frames: [Int: Frame] = [:]

    init(source: String) { self.source = source }
    func observe(_ frame: Frame) {
        guard frame.asked > 0, reply?.asked == nil || reply?.asked == frame.asked else { return }
        // Before the RPC answer an older creating snapshot can also arrive.
        if frames.count >= 4, frames[frame.asked] == nil, let oldest = frames.keys.min() {
            frames.removeValue(forKey: oldest)
        }
        frames[frame.asked] = frame
    }
    var current: Frame? { (reply?.asked).flatMap { frames[$0] } }
    var awaitingProject: Bool {
        reply?.opened == true ||
            (current?.opened == true && ["done", "empty", "failed"].contains(current?.state ?? ""))
    }

    // The watchdog offers a way out without turning an uncertain result into a
    // cancellation, clearing the request's identity, or preempting a late receipt.
    @discardableResult func watchdogElapsed(_ wait: Wait) -> Bool {
        guard outcome == .waiting else { return false }
        switch wait {
        case .scan: guard !stopRequested, !awaitingProject else { return false }
        case .stop: guard stopRequested, !awaitingProject else { return false }
        case .binding: guard awaitingProject else { return false }
        }
        recovery = wait
        return true
    }

    private func opened(_ project: ProjectBinding, _ message: String, _ disposition: Disposition) -> Outcome {
        .open(project, stopRequested ? "The map opened before the service confirmed a stop. \(message)" : message, disposition)
    }

    var outcome: Outcome {
        guard let reply = reply else { return .waiting }
        let root = reply.repo ?? source
        guard root.hasPrefix("/"), source.hasPrefix("/") else { return .closed("The service did not identify the source folder.") }
        let r = URL(fileURLWithPath: root).resolvingSymlinksInPath().standardizedFileURL.pathComponents
        let s = URL(fileURLWithPath: source).resolvingSymlinksInPath().standardizedFileURL.pathComponents
        guard s.starts(with: r) else { return .closed("The service returned a different checkout.") }
        if reply.opened == true && reply.asked == nil {
            // A fresh project notification plus this specific createMap reply: the host
            // checked the saved map's exact source before reusing it.
            guard let p = project, !p.revision.isEmpty, p.map.hasPrefix("/"),
                  ProjectBinding.sameLocation(p.repo, root) else { return .waiting }
            return opened(p, "Opened the existing map for this source folder.", .available)
        }
        guard let id = reply.asked, id > 0, reply.opened != true else { return .closed("The service did not identify the draft request.") }
        guard let frame = frames[id] else { return .waiting }
        switch frame.state {
        case "reading", "stopping": return .waiting
        case "cancelled": return .closed("Draft stopped by the service. No new map was opened.")
        case "failed" where frame.opened != true: return .closed(frame.problem ?? "The first map could not be made.")
        case "done", "empty", "failed": break
        default: return .closed("The service returned an unknown draft outcome.")
        }
        guard frame.opened == true, frame.aside == false,
              let repo = frame.repo, ProjectBinding.sameLocation(repo, root),
              ProjectBinding.sameLocation(frame.source ?? repo, source),
              let file = frame.map, file.hasPrefix("/") else {
            return .closed("The draft did not open for the selected source. No map was adopted.")
        }
        guard let p = project, !p.revision.isEmpty, ProjectBinding.sameLocation(p.repo, repo),
              ProjectBinding.sameLocation(p.map, file) else { return .waiting }
        switch frame.state {
        case "failed": return opened(p, frame.problem ?? "The new read failed. The earlier map was retained.", .retained)
        case "empty": return opened(p, frame.problem ?? "No steps were found. This draft has not been reviewed.", .empty)
        default: return opened(p, "First map drafted locally, not yet reviewed.", .available)
        }
    }
}

struct FeatureMap: Decodable {
    struct Group: Decodable {
        struct Route: Decodable {
            let kind, path, method, file: String
            let line: Int
            var label: String { method.isEmpty ? path : "\(method) \(path)" }
        }
        let id, name: String
        let ids, files: [String]
        let shared, affected: [Int]
        let routes: [Route]
        let readOnlyFile: String?
        let evidenceOnly, affectedLimited: Bool
        var grantable: Bool { !evidenceOnly && readOnlyFile == nil && !ids.isEmpty && !files.isEmpty }
        var pinnableFile: String? { evidenceOnly ? nil : readOnlyFile }

        private enum CodingKeys: String, CodingKey {
            case id, name, ids, files, shared, affected, routes, readOnlyFile, evidenceOnly, affectedLimited
        }

        init(from decoder: Decoder) throws {
            let values = try decoder.container(keyedBy: CodingKeys.self)
            id = try values.decode(String.self, forKey: .id)
            name = try values.decode(String.self, forKey: .name)
            ids = try values.decode([String].self, forKey: .ids)
            files = try values.decode([String].self, forKey: .files)
            shared = try values.decode([Int].self, forKey: .shared)
            affected = try values.decode([Int].self, forKey: .affected)
            routes = try values.decode([Route].self, forKey: .routes)
            readOnlyFile = try values.decodeIfPresent(String.self, forKey: .readOnlyFile)
            // Old projections omit both flags. An explicit invalid value is not a grant.
            evidenceOnly = values.contains(.evidenceOnly) ? try values.decode(Bool.self, forKey: .evidenceOnly) : false
            affectedLimited = values.contains(.affectedLimited) ? try values.decode(Bool.self, forKey: .affectedLimited) : false
        }
    }
    struct Link: Decodable {
        let from, to: Int
        let kind, label: String
        let file, targetFile: String
        let line, targetLine: Int
    }
    struct Coverage: Decodable {
        let parsed, skipped, unmatched: Int
        let limited: Bool
    }
    struct Scope: Equatable {
        let files, lockedFiles: [String]
        let lockedBy: [Int]
        let containsEmptyGroup: Bool
        var canReview: Bool { !files.isEmpty && !containsEmptyGroup }
    }

    let revision: String
    let groups: [Group]
    let links: [Link]
    let coverage: Coverage

    static func decode(_ data: Data, currentRevision: String) throws -> Self {
        let map = try JSONDecoder().decode(Self.self, from: data)
        let ids = map.groups.map(\.id)
        guard !map.revision.isEmpty, map.revision == currentRevision else {
            throw DesktopError.message("The map has changed. Reload it before selecting any files.")
        }
        guard Set(ids).count == ids.count,
              !ids.contains(where: \.isEmpty),
              map.groups.allSatisfy({ group in
                  (group.readOnlyFile == nil || group.files.isEmpty)
                      && group.shared.allSatisfy(map.groups.indices.contains)
                      && group.affected.allSatisfy(map.groups.indices.contains)
              }),
              map.links.allSatisfy({ map.groups.indices.contains($0.from) && map.groups.indices.contains($0.to) })
        else {
            throw DesktopError.message("The engine returned an invalid feature map. Nothing is allowed to change.")
        }
        return map
    }

    func titles() -> [String] {
        let counts = Dictionary(grouping: groups, by: { $0.name.lowercased() }).mapValues(\.count)
        return groups.map { group in
            guard counts[group.name.lowercased(), default: 0] > 1 else { return group.name }
            return "\(group.name) · \(group.id)"
        }
    }

    func visible(query: String, names: [String]) -> [Int] {
        let query = query.trimmingCharacters(in: .whitespacesAndNewlines)
        let matching = groups.indices.filter { i in
            let group = groups[i]
            return query.isEmpty || ([names[i], group.id] + group.ids + group.files
                + group.routes.flatMap { [$0.label, $0.file] } + [group.readOnlyFile ?? ""])
                .contains { $0.localizedCaseInsensitiveContains(query) }
        }
        guard matching.count > 1 else { return matching }
        // Only explicit edges affect order. Cycles and islands are shown once.
        let included = Set(matching)
        var next: [Int: [Int]] = [:], incoming = Set<Int>()
        for link in links where link.from != link.to && included.contains(link.from) && included.contains(link.to) {
            next[link.from, default: []].append(link.to)
            incoming.insert(link.to)
        }
        let starts = matching.filter { !incoming.contains($0) } + matching.filter { incoming.contains($0) }
        var remaining = included, ordered: [Int] = []
        for first in starts {
            var item: Int? = first
            while let i = item, remaining.remove(i) != nil {
                ordered.append(i)
                item = next[i]?.first(where: remaining.contains)
            }
        }
        return ordered
    }

    func scope(for selection: Set<String>) -> Scope {
        let chosen = groups.indices.filter { selection.contains(groups[$0].id) && groups[$0].grantable }
        let allowed = Set(chosen.flatMap { groups[$0].files })
        // Independently subtract every remaining owner, rather than ever trusting an
        // impact arrow or case-folding two distinct Unix paths into one permission.
        let picked = Set(chosen)
        let listed = Set(chosen.flatMap { groups[$0].shared }).subtracting(picked)
        var lockedBy = Set<Int>(), excluded = Set<String>()
        for i in groups.indices where !picked.contains(i) {
            let overlap = Set(groups[i].files).intersection(allowed)
            if !overlap.isEmpty || listed.contains(i) { lockedBy.insert(i) }
            excluded.formUnion(overlap)
        }
        let files = allowed.subtracting(excluded)
        return Scope(files: files.sorted(), lockedFiles: excluded.sorted(), lockedBy: lockedBy.sorted(),
                     containsEmptyGroup: chosen.count != selection.count
                         || chosen.contains { Set(groups[$0].files).isDisjoint(with: files) })
    }

    func affected(by selection: Set<String>) -> [Int] {
        let picked = groups.indices.filter { selection.contains(groups[$0].id) }
        return Set(picked.flatMap { groups[$0].affected }).subtracting(picked).sorted()
    }

    func affectedIsLimited(by selection: Set<String>) -> Bool {
        groups.contains { $0.affectedLimited && selection.contains($0.id) }
    }

    func evidence(for i: Int, names: [String]) -> [String] {
        let group = groups[i]
        func location(_ file: String, _ line: Int) -> String {
            guard !file.isEmpty else { return "" }
            return line > 0 ? "\(file):\(line)" : file
        }
        var facts = group.routes.map { "\($0.label)   \(location($0.file, $0.line))" }
        if let file = group.readOnlyFile {
            facts.append((group.evidenceOnly ? "Read-only evidence" : "Not yet mapped") + "   \(file)")
        }
        facts += links.lazy.filter { $0.from == i || $0.to == i }.map { link in
            let related = "\(names[link.from]) → \(names[link.to])"
            return ([related, link.label, location(link.file, link.line), location(link.targetFile, link.targetLine)])
                .filter { !$0.isEmpty }.joined(separator: "   ")
        }
        return facts
    }
}

// Present itemized evidence from the selected task; this view cannot sign off or
// grant permission. The host filters obsolete stage verdicts in row.status,
// but a row's individual historical stage notes need not share its freshness.
enum BeginnerAcceptanceReport {
    static func isArchived(_ task: [String: Any]) -> Bool {
        (task["acceptance"] as? [String: Any])?["evidenceState"] as? String == "archived"
    }

    static func lines(for task: [String: Any]) -> [String] {
        typealias Row = [String: Any]
        let unreadable = ["Itemized acceptance evidence is unavailable. No verdict is shown."]
        guard let acceptance = task["acceptance"] as? Row else { return unreadable }
        guard let flag = acceptance["applies"] as? NSNumber,
              CFGetTypeID(flag) == CFBooleanGetTypeID(),
              let rows = acceptance["rows"] as? [Row] else { return unreadable }
        guard flag.boolValue else {
            return rows.isEmpty
                ? ["No itemized acceptance criteria. Scope and required test checks still apply."] : unreadable
        }
        guard !rows.isEmpty else { return unreadable }

        let checks = task["redlines"] as? Row
        let checkRows = checks?["rows"] as? [Row]
        let knownResults = Set(["passed", "failed", "stale", "unverified", "notApplicable"])
        let hasRedlines = checkRows.map { rows in
            !rows.isEmpty && rows.allSatisfy { row in
                guard let title = row["title"] as? String, !title.isEmpty,
                      let result = row["result"] as? String else { return false }
                return knownResults.contains(result)
            }
        } ?? false
        let checked = task["running"] is NSNull && !(task["error"] is String)
            && checks?["state"] as? String == "ready" && hasRedlines
        let labels = ["passed": "Recorded pass", "failed": "Failed", "open": "Open · no current verdict",
                      "needs_reason": "Sign-off reason required", "waived": "Waived · not a pass"]
        let archived = isArchived(task)
        let heading: String
        if archived {
            heading = checked ? "Acceptance criteria · archived host check (not a sign-off)"
                              : "Acceptance criteria · archived host results unavailable"
        } else {
            heading = checked ? "Acceptance criteria · last host check (not a sign-off)"
                              : "Acceptance criteria · awaiting verified host results"
        }
        var result = [heading, archived ? "Archived review only; this is not a current worktree check."
                                        : "Read the change report again after changing the worktree."]
        var keys = Set<String>()
        func nonblank(_ raw: Any?) -> String? {
            guard let text = raw as? String else { return nil }
            let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
            return trimmed.isEmpty ? nil : trimmed
        }
        for row in rows {
            guard let key = nonblank(row["key"]), keys.insert(key).inserted,
                  let text = nonblank(row["text"]) else { return unreadable }
            let status = row["status"] as? String ?? ""
            result.append("\(key). \(text) — \(checked ? (labels[status] ?? "Not verified") : "Not verified")")
            guard checked, status == "failed", let stages = row["stages"] as? [Row] else { continue }
            var seen = Set<String>()
            for stage in stages where stage["verdict"] as? String == "failed" {
                guard let reason = nonblank(stage["reason"]) else { continue }
                let source = nonblank(stage["role"]) ?? nonblank(stage["stage"]) ?? "Stage"
                let line = "  Recorded failure reason (may be from an earlier review) · \(source): \(reason)"
                if seen.insert(line).inserted { result.append(line) }
            }
        }
        return result
    }
}

enum FeatureMapSelfTest {
    static func run() throws {
        let json = """
        {"revision":"r1","groups":[
          {"id":"checkout","name":"Checkout","ids":["view"],"files":["src/a","src/shared"],"shared":[1],"affected":[1],"routes":[]},
          {"id":"orders","name":"Orders","ids":["api"],"files":["src/b","src/shared"],"shared":[0],"affected":[0],"routes":[]},
          {"id":"later","name":"Orders","ids":[],"files":[],"shared":[],"affected":[],"routes":[],"readOnlyFile":"src/help.py"},
          {"id":"standalone","name":"Upload","ids":["upload"],"files":["src/Upload","src/upload"],"shared":[],"affected":[],"routes":[],"affectedLimited":true},
          {"id":"draft-evidence","name":"Draft Evidence","ids":[],"files":[],"shared":[],"affected":[],"routes":[],"readOnlyFile":"src/draft-only.py","evidenceOnly":true}
        ],"links":[{"from":0,"to":1,"kind":"http","label":"/orders","file":"src/a","line":4,"targetFile":"src/b","targetLine":8},
                    {"from":1,"to":0,"kind":"call","label":"","file":"","line":0,"targetFile":"","targetLine":0}],
        "coverage":{"parsed":2,"skipped":1,"unmatched":0,"limited":false}}
        """
        func check(_ condition: @autoclosure () -> Bool, _ detail: String) throws {
            guard condition() else { throw DesktopError.message("Feature-map self-test: \(detail)") }
        }
        // Use the host's actual JSON types. Verify display text only, never authorize a task.
        let acceptanceJSON = """
        {"running":null,"redlines":{"state":"ready","rows":[{"title":"Workspace integrity","result":"passed"}]},"acceptance":{"applies":true,"rows":[
          {"key":"1","text":"Open once","status":"passed"},
          {"key":"2","text":"Do not duplicate","status":"failed","stages":[
            {"role":"Reviewer","verdict":"failed","reason":"shown twice"},
            {"role":"Reviewer","verdict":"failed","reason":"shown twice"}]},
          {"key":"3","text":"Trial","status":"open","stages":[{"verdict":"failed","reason":"obsolete"}]},
          {"key":"4","text":"Explain exception","status":"needs_reason"},
          {"key":"5","text":"Manual criterion","status":"waived"},
          {"key":"6","text":"New value","status":"unknown"}]}}
        """
        guard var candidate = try JSONSerialization.jsonObject(with: Data(acceptanceJSON.utf8)) as? [String: Any],
              var acceptance = candidate["acceptance"] as? [String: Any],
              var rows = acceptance["rows"] as? [[String: Any]] else { throw DesktopError.message("Acceptance fixture") }
        let shown = BeginnerAcceptanceReport.lines(for: candidate)
        try check(shown.contains("1. Open once — Recorded pass") && shown.contains("2. Do not duplicate — Failed")
                  && shown.contains("3. Trial — Open · no current verdict")
                  && shown.contains("4. Explain exception — Sign-off reason required")
                  && shown.contains("5. Manual criterion — Waived · not a pass")
                  && shown.contains("6. New value — Not verified")
                  && shown.filter { $0.contains("may be from an earlier review") && $0.contains("shown twice") }.count == 1
                  && !shown.contains(where: { $0.contains("obsolete") }), "current host aggregate and historical reason")
        func showsNoVerdicts(_ task: [String: Any]) -> Bool {
            let output = BeginnerAcceptanceReport.lines(for: task)
            return output.contains("1. Open once — Not verified") && !output.contains(where: { $0.contains("shown twice") })
        }
        var pending = candidate
        pending["redlines"] = ["state": "ready", "rows": []] as [String: Any]
        try check(showsNoVerdicts(pending), "no redline facts")
        pending["redlines"] = ["state": "ready", "rows": [["title": "Workspace"]]] as [String: Any]
        try check(showsNoVerdicts(pending), "malformed redline facts")
        pending["redlines"] = ["state": "checking", "rows": []] as [String: Any]
        try check(showsNoVerdicts(pending), "cached acceptance while checking")
        pending = candidate
        pending["running"] = ["role": "worker"]
        try check(showsNoVerdicts(pending), "running task")
        pending.removeValue(forKey: "running")
        try check(showsNoVerdicts(pending), "missing idle state")
        pending = candidate
        pending["error"] = "unreadable"
        try check(showsNoVerdicts(pending), "failed task read")
        guard let first = rows.first else { throw DesktopError.message("Empty acceptance fixture") }
        rows.append(first)
        acceptance["rows"] = rows
        candidate["acceptance"] = acceptance
        let unreadable = BeginnerAcceptanceReport.lines(for: [:])
        try check(BeginnerAcceptanceReport.lines(for: candidate) == unreadable, "duplicate criterion key")
        candidate["acceptance"] = ["applies": 1, "rows": [first]] as [String: Any]
        try check(BeginnerAcceptanceReport.lines(for: candidate) == unreadable, "numeric flag is not a boolean")
        candidate["acceptance"] = ["applies": false, "rows": [first]] as [String: Any]
        try check(BeginnerAcceptanceReport.lines(for: candidate) == unreadable, "contradictory criterion list")
        candidate["acceptance"] = ["applies": false, "rows": []] as [String: Any]
        try check(BeginnerAcceptanceReport.lines(for: candidate).first?.contains("required test checks still apply") == true,
                  "no itemized criteria is not a pass")
        let map = try FeatureMap.decode(Data(json.utf8), currentRevision: "r1")
        let names = map.titles()
        try check(map.scope(for: []).files.isEmpty, "nothing starts allowed")
        try check(map.visible(query: "", names: names).sorted() == [0, 1, 2, 3, 4], "cycle and islands")
        try check(map.visible(query: "HELP.PY", names: names) == [2], "search read-only paths")
        try check(names[1] != names[2], "distinct names for same title")
        try check(map.affected(by: ["orders"]) == [0], "impact does not imply permission")
        try check(map.affected(by: ["standalone"]).isEmpty
                  && map.affectedIsLimited(by: ["standalone"])
                  && !map.affectedIsLimited(by: ["orders"]), "empty partial impact is not conclusive")
        try check(map.groups[2].pinnableFile == "src/help.py" && !map.groups[2].grantable,
                  "older read-only tracked file may be pinned but not directly granted")
        try check(map.visible(query: "DRAFT-ONLY.PY", names: names) == [4]
                  && map.evidence(for: 4, names: names).contains("Read-only evidence   src/draft-only.py")
                  && map.groups[4].pinnableFile == nil && !map.groups[4].grantable
                  && !map.scope(for: ["draft-evidence"]).canReview,
                  "evidence-only path stays inspectable without pin or grant")
        for (field, invalidValue) in [("evidenceOnly", "null"), ("affectedLimited", "1")] {
            let malformed = json.replacingOccurrences(of: "\"\(field)\":true", with: "\"\(field)\":\(invalidValue)")
            try check((try? FeatureMap.decode(Data(malformed.utf8), currentRevision: "r1")) == nil,
                      "invalid \(field) must not silently clear the flag")
        }
        try check(map.scope(for: ["orders"]).files == ["src/b"], "shared file stays locked")
        try check(map.scope(for: ["checkout", "orders"]).files == ["src/a", "src/b", "src/shared"], "all owners allowed")
        try check(map.scope(for: ["later"]).canReview == false, "read-only cannot be granted")
        try check(map.scope(for: ["standalone"]).files == ["src/Upload", "src/upload"], "two Unix paths are distinct")
        try check(map.evidence(for: 1, names: names).first?.contains("src/b:8") == true, "target evidence")
        try check((try? FeatureMap.decode(Data(json.utf8), currentRevision: "r2")) == nil, "stale revision rejected")
        let invalid = json.replacingOccurrences(of: "\"to\":1", with: "\"to\":99")
        try check((try? FeatureMap.decode(Data(invalid.utf8), currentRevision: "r1")) == nil, "invalid indices rejected")
        let temp = FileManager.default.temporaryDirectory.appendingPathComponent("coevon-preview-test-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: temp, withIntermediateDirectories: false, attributes: [.posixPermissions: 0o700])
        defer { try? FileManager.default.removeItem(at: temp) }
        let canonical = temp.resolvingSymlinksInPath().path
        let source = temp.appendingPathComponent("order.py")
        try "def order(): pass\n".write(to: source, atomically: true, encoding: .utf8)
        let preview = try SourcePreview.text(repo: canonical, file: "order.py", around: 1)
        try check(preview.contains("1  def order()"), "bounded source preview")
        let link = temp.appendingPathComponent("link.py")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: source)
        try check((try? SourcePreview.text(repo: canonical, file: "link.py", around: 1)) == nil, "symlink not followed")
        try check((try? SourcePreview.text(repo: canonical, file: "../order.py", around: 1)) == nil, "traversal unsupported")
        let draftSource = "/cold/checkout/src", draftRepo = "/cold/checkout", draftPath = "/cold/state/map.json"
        let bound = ProjectBinding(map: draftPath, repo: draftRepo, revision: "first")
        let ack = FirstMapIntake.Reply(asked: 7, repo: draftRepo)
        let done = FirstMapIntake.Frame(asked: 7, state: "done", repo: draftRepo, source: draftSource,
                                        map: draftPath, opened: true, aside: false)
        for early in [false, true] {
            let intake = FirstMapIntake(source: draftSource)
            if early { intake.project = bound; intake.observe(done) }
            try check(intake.outcome == .waiting, "project and draft before ACK cannot open a map")
            intake.reply = ack
            if !early {
                try check(intake.outcome == .waiting, "ACK alone cannot open a map")
                intake.observe(.init(asked: 6, state: "cancelled"))
                intake.project = bound
                try check(intake.outcome == .waiting, "unrelated prior draft cannot complete a request")
                intake.observe(done)
            }
            guard case .open(let opened, _, .available) = intake.outcome, opened == bound else {
                throw DesktopError.message("Feature-map self-test: matched draft did not open")
            }
        }
        let draft = FirstMapIntake(source: draftSource)
        draft.reply = ack
        draft.observe(done)
        draft.project = .init(map: "/cold/state/other.json", repo: draftRepo, revision: "other")
        try check(draft.outcome == .waiting, "wrong map from the same checkout cannot be adopted")
        var wrong = done
        wrong.source = "/cold/checkout/other"
        draft.observe(wrong)
        guard case .closed = draft.outcome else { throw DesktopError.message("mismatched source was not refused") }
        draft.project = bound
        draft.observe(.init(asked: 7, state: "stopping"))
        try check(draft.outcome == .waiting, "stop requested is not stopped")
        draft.observe(.init(asked: 7, state: "cancelled"))
        guard case .closed = draft.outcome else { throw DesktopError.message("cancelled draft opened") }
        draft.observe(.init(asked: 7, state: "failed", problem: "host failure"))
        try check(draft.outcome == .closed("host failure"), "failed draft does not open an earlier map")
        let kept: FirstMapIntake.Frame = .init(asked: 7, state: "failed", repo: draftRepo, source: draftSource, map: draftPath, opened: true, aside: false, problem: "retained prior map")
        draft.observe(kept)
        try check(draft.outcome == .open(bound, "retained prior map", .retained), "an explicitly retained map remains marked read-only")
        let empty = FirstMapIntake(source: draftSource)
        empty.reply = ack
        let emptyFrame = FirstMapIntake.Frame(asked: 7, state: "empty", repo: draftRepo, source: draftSource,
                                             map: draftPath, opened: true, aside: false)
        empty.observe(emptyFrame)
        try check(!empty.watchdogElapsed(.scan) && empty.watchdogElapsed(.binding) && empty.recovery == .binding,
                  "empty terminal without matching project requires binding recovery, not scan recovery")
        try check(empty.outcome == .waiting, "binding timeout must not open or discard an empty map")
        empty.project = bound
        try check(empty.outcome == .open(bound, "No steps were found. This draft has not been reviewed.", .empty),
                  "confirmed empty draft stays distinct from editable work")
        try check(!FirstMapIntake.Disposition.permitsChanges(hostEmpty: true, explicitlyReadOnly: false)
                  && !FirstMapIntake.Disposition.permitsChanges(hostEmpty: nil, explicitlyReadOnly: false)
                  && !FirstMapIntake.Disposition.permitsChanges(hostEmpty: false, explicitlyReadOnly: true)
                  && FirstMapIntake.Disposition.permitsChanges(hostEmpty: false, explicitlyReadOnly: false),
                  "host-confirmed nonempty map is necessary; an empty or retained outcome stays read-only")
        let race = FirstMapIntake(source: draftSource)
        race.reply = ack
        race.observe(.init(asked: 7, state: "reading", stage: "listing"))
        try check(!race.watchdogElapsed(.stop) && race.watchdogElapsed(.scan) && race.recovery == .scan,
                  "long read exposes recovery without asking the service to stop")
        race.stopRequested = true
        race.stopSent = true
        race.observe(.init(asked: 7, state: "stopping"))
        try check(race.watchdogElapsed(.stop) && race.recovery == .stop && race.outcome == .waiting,
                  "lost stop receipt exposes recovery without claiming cancellation")
        race.project = bound
        race.observe(done)
        try check(race.outcome == .open(bound, "The map opened before the service confirmed a stop. First map drafted locally, not yet reviewed.", .available)
                  && !race.watchdogElapsed(.stop), "completion can win the stop race and keeps its real outcome")
        let recoveredStop = FirstMapIntake(source: draftSource)
        recoveredStop.reply = ack
        recoveredStop.stopRequested = true
        try check(recoveredStop.watchdogElapsed(.stop), "missing stop receipt can time out")
        recoveredStop.observe(.init(asked: 7, state: "cancelled"))
        try check(recoveredStop.outcome == .closed("Draft stopped by the service. No new map was opened."),
                  "late matching cancellation is accepted after the watchdog")
        let reused = FirstMapIntake(source: draftSource)
        reused.reply = .init(opened: true, repo: draftRepo)
        try check(reused.outcome == .waiting, "saved-map ACK without matching project")
        reused.project = bound
        guard case .open = reused.outcome else { throw DesktopError.message("bound saved map was not reused") }
        print("feature-map-model-self-test: ok")
    }
}
