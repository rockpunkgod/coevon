import Foundation

/// What can be put into a sentence: numbers pick the plural form, anything else is put in as text.
public enum Fill {
    case number(Int)
    case text(String)
}
public protocol Filling {
    var fill: Fill { get }
}
extension Int: Filling { public var fill: Fill { .number(self) } }
extension String: Filling { public var fill: Fill { .text(self) } }

/// The window's words in the person's language: the same Fluent files as the background service. A word missing in a
/// language falls back to English, then Chinese, then to its id, so nothing is ever blank.
public enum Words {
    /// The six official languages of the United Nations, in the UN's order, each named in itself.
    public static let languages: [(code: String, name: String)] = [
        ("ar", "العربية"), ("zh-CN", "中文"), ("en", "English"), ("fr", "Français"), ("ru", "Русский"), ("es", "Español"),
    ]
    /// Where the Fluent files are.
    public static var folder = URL(fileURLWithPath: "/")
    public private(set) static var current = "zh-CN"
    /// What the person chose: a language, or "" to follow the system.
    public private(set) static var choice = ""
    /// The languages the system prefers, best first, as the system names them.
    public static var system: [String] = []
    private static var files: [String: [String: [Piece]]] = [:]

    public static func choose(_ code: String) {
        choice = languages.contains { $0.code == code } ? code : ""
        set(choice.isEmpty ? ofSystem : choice)
    }
    /// The first language the person's system prefers that this program speaks.
    private static var ofSystem: String {
        for name in system {
            let two = name.prefix { !"_-.".contains($0) }
            if let l = languages.first(where: { $0.code.prefix { $0 != "-" } == two }) { return l.code }
        }
        return "en"
    }
    public static func set(_ code: String) {
        if languages.contains(where: { $0.code == code }) { current = code }
    }

    /// Words that name something only Windows has are said for this system instead.
    private static func here(_ id: String) -> String {
        switch id {
        case "menu-reveal": "menu-reveal-finder"
        case "tasks-open-in-file-explorer": "tasks-open-in-finder"
        case "tasks-tests-can-only-run": "tasks-tests-can-only-run-unix"
        // Claude Proxy Guard exists only for Windows.
        case "mapdata-claude-code-sends-list": "mapdata-claude-code-sends-list-unix"
        case "mapdata-claude-code-sends-plan": "mapdata-claude-code-sends-plan-unix"
        case "mapdata-gemini-agy-sends-list": "mapdata-gemini-agy-sends-list-unix"
        case "mapdata-gemini-agy-sends-plan": "mapdata-gemini-agy-sends-plan-unix"
        case "engine-installation-incomplete-archmap-exe": "engine-installation-incomplete-unix"
        case "host-installation-incomplete-archmap-host": "host-installation-incomplete-unix"
        default: id
        }
    }

    static func say(_ id: String, _ args: some Sequence<(key: String, value: any Filling)>) -> String {
        let id = here(id)
        for code in current == "zh-CN" ? ["zh-CN"] : [current, "en", "zh-CN"] {
            if files[code] == nil {
                let text = (try? String(contentsOf: folder.appendingPathComponent("\(code).ftl"), encoding: .utf8)) ?? ""
                files[code] = Fluent.read(text)
            }
            if let pieces = files[code]?[id] { return macKeys(Fluent.fill(pieces, args.map { ($0.key, $0.value.fill) }, code)) }
        }
        return id
    }

    /// Keys as a Mac names them. The command key does there what Ctrl does elsewhere.
    static func macKeys(_ words: String) -> String {
        guard ["Ctrl", "Alt+", "Shift+", "Maj+", "Mayús+"].contains(where: words.contains) else { return words }
        let keys = [
            // With Shift and a digit the system takes pictures of the screen.
            ("Ctrl+Shift+1", "⌥⌘1"), ("Ctrl+Maj+1", "⌥⌘1"), ("Ctrl+Mayús+1", "⌥⌘1"),
            ("Ctrl+Shift+", "⇧⌘"), ("Ctrl+Maj+", "⇧⌘"), ("Ctrl+Mayús+", "⇧⌘"),
            ("Ctrl+Y", "⇧⌘Z"), ("Ctrl+Enter", "⌘↩"), ("Ctrl+", "⌘"), ("Ctrl", "⌘"),
            ("Alt+", "⌥"), ("Shift+", "⇧"), ("Maj+", "⇧"), ("Mayús+", "⇧"),
        ]
        return keys.reduce(words) { $0.replacingOccurrences(of: $1.0, with: $1.1) }
    }

    /// The line a change order gets when the interface isn't in Chinese: the order is written for an agent in Chinese, and
    /// asks it to reply, and to name things on the map, in the person's language.
    public static var replyLine: String {
        let names = [
            "en": "英语（English）", "fr": "法语（Français）", "es": "西班牙语（Español）", "ru": "俄语（Русский）", "ar": "阿拉伯语（العربية）",
        ]
        guard let name = names[current] else { return "" }
        return "\n【回复语言】用\(name)写你的回复、方案、交付单和退回单；写进地图的名字和说明也用\(name)。代码、文件名和命令保持原样。"
    }
}

/// The words of an id, with what is named put in.
public func tr(_ id: String, _ args: KeyValuePairs<String, any Filling> = [:]) -> String { Words.say(id, args) }

/// The project's own words inside a sentence of ours, kept apart in Arabic so each reads in its own direction.
public func data(_ value: String) -> String {
    Words.current == "ar" && !value.isEmpty ? "\u{2068}\(value)\u{2069}" : value
}
public func joined(_ items: some Sequence<String>) -> String { items.joined(separator: tr("list-sep")) }

// MARK: - Fluent

indirect enum Piece {
    case text(String)
    case name(String)
    case choice(String, [(key: String, pieces: [Piece])], otherwise: Int)
}

/// As much of Fluent as these files use: words, `{ $name }`, `{"literal"}` and a choice by number.
enum Fluent {
    static func read(_ text: String) -> [String: [Piece]] {
        var out: [String: [Piece]] = [:]
        var id = "", lines: [Substring] = []
        func end() {
            if !id.isEmpty { out[id] = pieces(lines) }
            (id, lines) = ("", [])
        }
        var depth = 0
        for line in text.split(separator: "\n", omittingEmptySubsequences: false) {
            if depth == 0, let first = line.first, first != " ", first != "}" {
                end()
                if first.isASCII, first.isLetter, let eq = line.range(of: " =") {
                    id = String(line[..<eq.lowerBound])
                    lines = [line[eq.upperBound...].drop { $0 == " " }]
                }
            } else {
                lines.append(line)
            }
            for c in line {
                if c == "{" { depth += 1 }
                if c == "}" { depth = max(0, depth - 1) }
            }
        }
        end()
        return out
    }

    private static func pieces(_ lines: [Substring]) -> [Piece] {
        var lines = lines
        while let last = lines.last, last.allSatisfy({ $0 == " " }) { lines.removeLast() }
        // Words that begin on the line after their id.
        let first = lines.first?.isEmpty == true ? 1 : 0
        // What all the lines after the first are set in by is not part of the words, outside a choice's braces.
        var depth = 0, indent = Int.max
        for (i, line) in lines.enumerated() {
            if i > 0, depth == 0, !line.allSatisfy({ $0 == " " }) { indent = min(indent, line.prefix { $0 == " " }.count) }
            for c in line { depth += c == "{" ? 1 : c == "}" ? -1 : 0 }
        }
        depth = 0
        var text = ""
        for (i, line) in lines.enumerated() {
            if i > first { text += "\n" }
            text += i > 0 && depth == 0 && indent != .max ? line.dropFirst(min(indent, line.prefix { $0 == " " }.count)) : line
            for c in line { depth += c == "{" ? 1 : c == "}" ? -1 : 0 }
        }
        if let end = text.lastIndex(where: { $0 != " " && $0 != "\n" }) { text = String(text[...end]) }
        var at = text.startIndex
        return pattern(text, &at, inside: false)
    }

    /// Words until the end, or inside a choice until the next variant or the closing brace.
    private static func pattern(_ s: String, _ at: inout String.Index, inside: Bool) -> [Piece] {
        var out: [Piece] = [], plain = ""
        func flush() {
            if !plain.isEmpty { out.append(.text(plain)) }
            plain = ""
        }
        while at < s.endIndex {
            let c = s[at]
            if inside {
                if c == "}" { break }
                if c == "\n" {
                    let next = s[at...].drop { $0 == "\n" || $0 == " " }
                    if next.first == "[" || next.first == "*" || next.first == "}" { break }
                    // A line that goes on inside a variant: its indent is not part of the words.
                    plain += "\n"
                    at = next.startIndex
                    continue
                }
            }
            if c == "{" {
                flush()
                s.formIndex(after: &at)
                out.append(placeable(s, &at))
            } else {
                plain.append(c)
                s.formIndex(after: &at)
            }
        }
        flush()
        return out
    }
    private static func skip(_ s: String, _ at: inout String.Index) {
        while at < s.endIndex, s[at] == " " || s[at] == "\n" { s.formIndex(after: &at) }
    }
    private static func placeable(_ s: String, _ at: inout String.Index) -> Piece {
        skip(s, &at)
        guard at < s.endIndex else { return .text("") }
        if s[at] == "\"" {
            let from = s.index(after: at)
            let end = s[from...].firstIndex(of: "\"") ?? s.endIndex
            at = s[end...].firstIndex(of: "}").map(s.index(after:)) ?? s.endIndex
            return .text(String(s[from..<end]))
        }
        s.formIndex(after: &at)
        let name = String(s[at...].prefix { $0.isLetter || $0.isNumber || $0 == "_" || $0 == "-" })
        at = s.index(at, offsetBy: name.count)
        skip(s, &at)
        guard s[at...].hasPrefix("->") else {
            at = s[at...].firstIndex(of: "}").map(s.index(after:)) ?? s.endIndex
            return .name(name)
        }
        at = s.index(at, offsetBy: 2)
        var variants: [(key: String, pieces: [Piece])] = [], otherwise = 0
        while true {
            skip(s, &at)
            guard at < s.endIndex, s[at] != "}" else { break }
            if s[at] == "*" {
                otherwise = variants.count
                s.formIndex(after: &at)
            }
            guard s[at] == "[", let close = s[at...].firstIndex(of: "]") else { break }
            let key = s[s.index(after: at)..<close].trimmingCharacters(in: .whitespaces)
            at = s.index(after: close)
            while at < s.endIndex, s[at] == " " { s.formIndex(after: &at) }
            variants.append((key, pattern(s, &at, inside: true)))
        }
        if at < s.endIndex { s.formIndex(after: &at) }
        return .choice(name, variants, otherwise: otherwise)
    }

    static func fill(_ pieces: [Piece], _ args: [(key: String, value: Fill)], _ code: String) -> String {
        var out = ""
        for p in pieces {
            switch p {
            case .text(let t): out += t
            case .name(let n):
                switch args.first(where: { $0.key == n })?.value {
                case .number(let v): out += String(v)
                case .text(let v): out += v
                case nil: out += "{$\(n)}"
                }
            case .choice(let n, let variants, let otherwise):
                var pick = variants[otherwise]
                if case .number(let v) = args.first(where: { $0.key == n })?.value {
                    pick = variants.first { $0.key == String(v) } ?? variants.first { $0.key == plural(abs(v), code) } ?? pick
                }
                out += fill(pick.pieces, args, code)
            }
        }
        return out
    }

    /// Unicode's plural rules for whole numbers in our languages.
    static func plural(_ n: Int, _ code: String) -> String {
        let million = n != 0 && n % 1_000_000 == 0
        switch code {
        case "en": return n == 1 ? "one" : "other"
        case "fr": return n <= 1 ? "one" : million ? "many" : "other"
        case "es": return n == 1 ? "one" : million ? "many" : "other"
        case "ru":
            let (ten, hundred) = (n % 10, n % 100)
            if ten == 1, hundred != 11 { return "one" }
            return (2...4).contains(ten) && !(12...14).contains(hundred) ? "few" : "many"
        case "ar":
            if n <= 2 { return ["zero", "one", "two"][n] }
            return (3...10).contains(n % 100) ? "few" : n % 100 >= 11 ? "many" : "other"
        default: return "other"
        }
    }
}
