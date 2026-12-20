import Foundation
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
        var grantable: Bool { readOnlyFile == nil && !ids.isEmpty && !files.isEmpty }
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

    func evidence(for i: Int, names: [String]) -> [String] {
        let group = groups[i]
        func location(_ file: String, _ line: Int) -> String {
            guard !file.isEmpty else { return "" }
            return line > 0 ? "\(file):\(line)" : file
        }
        var facts = group.routes.map { "\($0.label)   \(location($0.file, $0.line))" }
        if let file = group.readOnlyFile { facts.append("Not yet mapped   \(file)") }
        facts += links.lazy.filter { $0.from == i || $0.to == i }.map { link in
            let related = "\(names[link.from]) → \(names[link.to])"
            return ([related, link.label, location(link.file, link.line), location(link.targetFile, link.targetLine)])
                .filter { !$0.isEmpty }.joined(separator: "   ")
        }
        return facts
    }
}

enum FeatureMapSelfTest {
    static func run() throws {
        let json = """
        {"revision":"r1","groups":[
          {"id":"checkout","name":"Checkout","ids":["view"],"files":["src/a","src/shared"],"shared":[1],"affected":[1],"routes":[]},
          {"id":"orders","name":"Orders","ids":["api"],"files":["src/b","src/shared"],"shared":[0],"affected":[0],"routes":[]},
          {"id":"later","name":"Orders","ids":[],"files":[],"shared":[],"affected":[],"routes":[],"readOnlyFile":"src/help.py"},
          {"id":"standalone","name":"Upload","ids":["upload"],"files":["src/Upload","src/upload"],"shared":[],"affected":[],"routes":[]}
        ],"links":[{"from":0,"to":1,"kind":"http","label":"/orders","file":"src/a","line":4,"targetFile":"src/b","targetLine":8},
                    {"from":1,"to":0,"kind":"call","label":"","file":"","line":0,"targetFile":"","targetLine":0}],
        "coverage":{"parsed":2,"skipped":1,"unmatched":0,"limited":false}}
        """
        func check(_ condition: @autoclosure () -> Bool, _ detail: String) throws {
            guard condition() else { throw DesktopError.message("Feature-map self-test: \(detail)") }
        }
        let map = try FeatureMap.decode(Data(json.utf8), currentRevision: "r1")
        let names = map.titles()
        try check(map.scope(for: []).files.isEmpty, "nothing starts allowed")
        try check(map.visible(query: "", names: names).sorted() == [0, 1, 2, 3], "cycle and islands")
        try check(map.visible(query: "HELP.PY", names: names) == [2], "search read-only paths")
        try check(names[1] != names[2], "distinct names for same title")
        try check(map.affected(by: ["orders"]) == [0], "impact does not imply permission")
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
        print("feature-map-model-self-test: ok")
    }
}
