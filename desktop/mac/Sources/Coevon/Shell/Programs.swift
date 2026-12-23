// The programs this window works with, and where they are.

import CoevonCore
import Foundation

/// Why something did not work, in the person's words.
struct Problem: Error {
    var words: String
    init(_ words: String) { self.words = words }
}
extension Error {
    var said: String { (self as? Problem)?.words ?? localizedDescription }
}

enum Programs {
    private static let environment = ProcessInfo.processInfo.environment
    static func setting(_ name: String) -> String? { environment[name] }

    private static let known = (environment["PATH"] ?? "").split(separator: ":").map(String.init)
    /// Where programs are when this one was opened from the Finder, which does not know what the person's shell knows.
    private static let usual = [".local/bin", ".cargo/bin"].map { NSHomeDirectory() + "/" + $0 }
        + ["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin", "/usr/bin"]

    static func find(_ name: String) -> String? {
        (known + usual).map { "\($0)/\(name)" }.first { $0.hasPrefix("/") && isFile($0) }
    }
    /// A program installed with this one: beside it in the bundle, or on the path.
    static func own(_ name: String, _ variable: String) -> String? {
        if let chosen = setting(variable), chosen.hasPrefix("/"), isFile(chosen) { return chosen }
        guard let here = Bundle.main.executableURL?.resolvingSymlinksInPath().deletingLastPathComponent().path else { return find(name) }
        return ["\(here)/\(name)", "\(here)/../Helpers/\(name)", "\(here)/../libexec/coevon/\(name)"].first(where: isFile) ?? find(name)
    }
    /// The person's own search path with the usual places after it, so agents installed there are found.
    static let searchPath = usual.reduce(into: known) { all, p in if !all.contains(p), isFolder(p) { all.append(p) } }.joined(separator: ":")

    static func make(_ program: String, _ args: [String] = [], _ more: [String: String] = [:]) -> Process {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: program)
        p.arguments = args
        p.environment = environment.merging(["PATH": searchPath]) { $1 }.merging(more) { $1 }
        return p
    }
    static func kill(_ p: Process) { if p.isRunning { Darwin.kill(p.processIdentifier, SIGKILL) } }
}
