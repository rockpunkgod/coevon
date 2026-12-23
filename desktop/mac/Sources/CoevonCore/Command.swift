import Foundation

/// The command of a required test as the person sees it: one program and its arguments, run without a shell.
public struct Command: Equatable {
    public var program = ""
    public var args: [String] = []
    public var timeout = 120
    public init(_ program: String = "", _ args: [String] = [], timeout: Int = 120) {
        (self.program, self.args, self.timeout) = (program, args, timeout)
    }
    /// As the service keeps it.
    public init?(reading text: String) {
        guard let v = JSON(parsing: text), let program = v["program"].string else { return nil }
        self.init(program, (v["args"].array ?? []).map { $0.string ?? "" }, timeout: v["timeout_seconds"].int ?? 120)
    }
    public var json: JSON { ["program": JSON(program), "args": JSON(args), "timeout_seconds": .int(timeout)] }

    /// What this project's tests are most likely run with.
    public static func suggested(_ name: String, repo: String) -> Command {
        guard !repo.isEmpty, isFolder(repo) else { return Command() }
        if isFile(repo + "/Cargo.toml") { return Command("cargo", ["test", "-q"], timeout: 1800) }
        let key = name.replacingOccurrences(of: "-", with: "_").lowercased()
        let scripts = scripts(repo + "/tests")
        for file in scripts where (fileName(file) as NSString).deletingPathExtension.lowercased().contains(key) {
            let own = String(file.dropFirst(repo.count)).drop { $0 == "/" }
            let runs = (try? String(contentsOfFile: file, encoding: .utf8))?.contains("__main__") ?? false
            return runs ? Command("python3", ["-B", String(own)]) : Command("python3", ["-m", "pytest", "-q", String(own)], timeout: 600)
        }
        if isFile(repo + "/pyproject.toml") || isFile(repo + "/pytest.ini") || !scripts.isEmpty {
            return Command("python3", ["-m", "pytest", "-q"], timeout: 600)
        }
        return Command()
    }
    /// Python files in the tests folder and one folder down.
    private static func scripts(_ tests: String) -> [String] {
        func read(_ dir: String) -> [String] {
            ((try? FileManager.default.contentsOfDirectory(atPath: dir)) ?? []).sorted().map { dir + "/" + $0 }
        }
        let own = read(tests)
        return (own + own.filter(isFolder).flatMap(read)).filter { $0.hasSuffix(".py") && isFile($0) }
    }

    private static let looks = try! NSRegularExpression(
        pattern: [
            #"(?:authorization|proxy[-_]authorization|set-cookie|cookie|(?:[\w.-]+[-_])?(?:api[-_]?key|access[-_]?token|refresh[-_]?token|auth[-_]?token|password|passwd|secret|client[-_]?secret)|token)(?:[\s"'\\]*[:=]|\s+(?:bearer|basic)\s+)"#,
            #"(?:^|[\s"'])--?(?:[\w.-]+[-_])?(?:api[-_]?key|access[-_]?token|refresh[-_]?token|token|password|passwd|secret)\b"#,
            #"\b(?:bearer|basic)\s+[a-z0-9+/=_-]{12,}"#,
            #"\b(?:sk-(?:ant-)?|gh[pousr]_|github_pat_|xox[baprs]-)[a-z0-9_-]{15,}"#,
            #"\beyJ[a-z0-9_-]{8,}\.[a-z0-9_-]+\.[a-z0-9_-]+"#,
            #"://[^/\s]+:[^/@\s]+@"#,
        ].joined(separator: "|"), options: .caseInsensitive)
    /// Whether it carries something that must not be written down.
    public var secret: Bool {
        let stored = json.description
        return Self.looks.firstMatch(in: stored, range: NSRange(stored.startIndex..., in: stored)) != nil
            || stored.contains("PRIVATE KEY-----")
    }
    public var argsLine: String { args.map(Self.quote).joined(separator: " ") }

    private static func quote(_ arg: String) -> String {
        if !arg.isEmpty, !arg.contains(where: { $0.isWhitespace || $0 == "\"" }) { return arg }
        var out = "\"", slashes = 0
        for c in arg {
            if c == "\\" {
                slashes += 1
                continue
            }
            out += String(repeating: "\\", count: c == "\"" ? slashes * 2 + 1 : slashes)
            slashes = 0
            out.append(c)
        }
        return out + String(repeating: "\\", count: slashes * 2) + "\""
    }
    /// The words of a line; nothing when a quote is left open. A backslash is itself unless a quote follows.
    public static func split(_ line: String) -> [String]? {
        let c = Array(line)
        var out: [String] = [], word = "", quoted = false, any = false, i = 0
        while i < c.count {
            if c[i] == "\\" {
                let from = i
                while i < c.count, c[i] == "\\" { i += 1 }
                let n = i - from
                if i < c.count, c[i] == "\"" {
                    word += String(repeating: "\\", count: n / 2)
                    if n % 2 == 1 { word += "\"" } else { quoted.toggle() }
                    i += 1
                } else {
                    word += String(repeating: "\\", count: n)
                }
                any = true
                continue
            }
            if c[i] == "\"" {
                quoted.toggle()
                any = true
            } else if c[i].isWhitespace, !quoted {
                if any { out.append(word) }
                (word, any) = ("", false)
            } else {
                word.append(c[i])
                any = true
            }
            i += 1
        }
        if any { out.append(word) }
        return quoted ? nil : out
    }

    /// A program by the name the person knows it by.
    public static func name(of program: String) -> String { program.hasPrefix("/") ? fileName(program) : program }

    public struct Missing: Error, Equatable { public let words: String }
    /// The full path of what the person typed: a program of the system, a path, or one inside the project.
    public static func find(_ name: String, repo: String) -> Result<String, Missing> {
        let missing = Result<String, Missing>.failure(Missing(words: tr("tasks-can-t-find-program", ["name": name])))
        func runs(_ path: String) -> Bool { isFile(path) && FileManager.default.isExecutableFile(atPath: path) }
        if name.hasPrefix("/") { return runs(name) ? .success(name) : missing }
        if name.contains("/") {
            if repo.isEmpty { return missing }
            if name.split(separator: "/").contains("..") { return .failure(Missing(words: tr("tasks-program-must-be-inside"))) }
            let own = fullPath(repo + "/" + name)
            return runs(own) ? .success(own) : missing
        }
        let path = ProcessInfo.processInfo.environment["PATH"] ?? ""
        let found = path.split(separator: ":").filter { $0.hasPrefix("/") }.map { "\($0)/\(name)" }.first(where: runs)
        return found.map(Result.success) ?? missing
    }
}
