// The map engine's command line (`coevon`): reads maps and makes the edits a person approves.

import CoevonCore
import Foundation

enum Engine {
    /// Runs the engine on a map. A task that is cancelled ends the program.
    static func run(_ map: String, _ args: [String], input: String? = nil) async throws -> String {
        guard isFile(map) else { throw Problem(tr("engine-map-file-not-found", ["mapPath": map])) }
        guard let program = Programs.own("coevon", "ARCHMAP_CLI") else { throw Problem(tr("engine-installation-incomplete-archmap-exe")) }
        // The engine says its problems in the interface language.
        let p = Programs.make(program, ["--map", map] + args, ["ARCHMAP_LANGUAGE": Words.current])
        if isFolder(parent(map)) { p.currentDirectoryURL = URL(fileURLWithPath: parent(map)) }
        // Pasted text never belongs on a command line or in a temporary file.
        let (to, out, err) = (input.map { _ in Pipe() }, Pipe(), Pipe())
        p.standardInput = to ?? FileHandle.nullDevice
        p.standardOutput = out
        p.standardError = err
        do { try p.run() } catch { throw Problem(tr("engine-map-engine-can-t")) }
        let (said, wrong) = await withTaskCancellationHandler {
            async let wrong = aside { err.fileHandleForReading.readDataToEndOfFile() }
            async let written: Void = aside {
                if let to, let input {
                    try? to.fileHandleForWriting.write(contentsOf: Data(input.utf8))
                    try? to.fileHandleForWriting.close()
                }
            }
            let said = await aside {
                let all = out.fileHandleForReading.readDataToEndOfFile()
                p.waitUntilExit()
                return all
            }
            await written
            return (said, await wrong)
        } onCancel: {
            Programs.kill(p)
        }
        if p.terminationReason == .exit, p.terminationStatus == 0 { return String(decoding: said, as: UTF8.self) }
        let lines = String(decoding: wrong, as: UTF8.self).split(whereSeparator: \.isNewline).map { String($0).trimmed }
        if let last = lines.last(where: { !$0.isEmpty }) { throw Problem(last) }
        let code = p.terminationReason == .exit ? Int(p.terminationStatus) : -1
        throw Problem(tr("engine-map-operation-failed-exit", ["exitCode": code]))
    }

    /// Large maps can carry thousands of source locations, so their JSON is read off the window's thread.
    private static func read<T>(_ text: String, _ make: @escaping (JSON) -> T) async throws -> T {
        guard let v = await aside({ JSON(parsing: text).map(make) }) else { throw Problem(tr("engine-reading-map-failed-engine")) }
        return v
    }
    static func query(_ map: String, _ args: [String]) async throws -> JSON { try await read(try await run(map, args)) { $0 } }

    static func load(_ map: String, repo: String?) async throws -> MapData {
        try await read(try await run(map, ["export"] + (repo.map { ["--repo", $0] } ?? []))) { MapData(MapDoc($0), path: map) }
    }
    static func guide(_ map: MapData) async throws -> Guide {
        try await read(try await run(map.path, ["--repo", map.repo, "guide"])) { Guide(GuideDoc($0)) }
    }

    struct NewModule {
        var id, name, kind, group, what: String
        var code, steps: [String]
    }
    static func add(_ m: NewModule, to map: String) async throws {
        // Each option and its value occupy one argument, including free text beginning with '-'.
        let own = ["--id=\(m.id)", "--name=\(m.name)", "--kind=\(m.kind)", "--group=\(m.group)", "--what=\(m.what)"]
        _ = try await run(map, ["add-module"] + own + m.code.map { "--code=\($0)" } + m.steps.map { "--step=\($0)" })
    }

    private static func check(_ opened: MapData, _ map: String, _ otherwise: String) throws {
        guard samePath(opened.path, map) || samePath(opened.doc.map, map) else { throw Problem(tr(otherwise)) }
    }
    /// `set-criteria`, `bind-tests`, `include-function`, `exclude-function` or `decision`.
    @discardableResult static func edit(_ opened: MapData, _ map: String, _ action: String, _ data: JSON) async throws -> String {
        try check(opened, map, "engine-map-switched")
        return try await run(map, ["--repo", opened.repo, action, "--expected", opened.doc.revision, "--data", data.description])
    }
    static func answer(_ opened: MapData, _ question: ActivityEvent, _ answer: String) async throws {
        try check(opened, question.map, "engine-open-map-workspace-question")
        _ = try await query(
            opened.path,
            ["--repo", opened.repo, "answer", "--question", question.id, "--answer", answer, "--expected", opened.doc.revision])
    }
    static func review(_ opened: MapData, _ p: ActivityEvent, approve: Bool, _ items: [ProposalItem]) async throws -> [Basket] {
        try check(opened, p.map, "engine-open-map-workspace-proposal")
        let data: JSON = [
            "action": approve ? "approve" : "reject", "expected": .string(p.id), "proposal": .string(p.data.text("proposal")),
            "items": JSON(items.map(\.json)),
        ]
        let value = try await query(opened.path, ["--repo", opened.repo, "review-proposal", "--data", data.description])
        if !approve { return [] }
        let mounted = p.data.strings("steps")
        return items.map { i in
            let ids = (mounted + [i.id].compactMap { $0 }).reduce(into: [String]()) { if !$0.contains($1) { $0.append($1) } }
            return Basket(ids: ids, action: "change", note: i.json.description, difference: i, approval: value.text("id"))
        }
    }
}
