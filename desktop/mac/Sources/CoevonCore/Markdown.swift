import Foundation

/// The Markdown agents write, as blocks. Nothing in it is ever loaded or run: images and local links are only named.
public enum Markdown {
    static let maxLines = 4000

    public enum Style: Equatable {
        case plain, code, bold, italic, gone
        /// A web address the person may open.
        case link(String)
    }
    public struct Span: Equatable {
        public var text: String
        public var style: Style
        public init(_ text: String, _ style: Style = .plain) { (self.text, self.style) = (text, style) }
    }
    public enum Block: Equatable {
        case heading(Int, [Span])
        case text([Span])
        case quote([Span])
        case item(depth: Int, mark: String, text: [Span])
        case code(language: String, text: String)
        case table([[[Span]]])
        case rule
        /// Said by this window, not by the text.
        case note(String)
    }

    private static func trim(_ s: some StringProtocol) -> String { s.trimmingCharacters(in: .whitespacesAndNewlines) }
    private static func start(_ s: Substring) -> Substring { s.drop { $0.isWhitespace } }
    private static func gap(_ s: Substring) -> Bool { s.first == " " || s.first == "\t" }

    private static func heading(_ line: Substring) -> (Int, String)? {
        let rest = line.drop { $0 == "#" }, level = line.count - rest.count
        guard (1...6).contains(level), gap(rest) else { return nil }
        var text = trim(rest)
        while text.hasSuffix("#") { text.removeLast() }
        while text.last?.isWhitespace == true { text.removeLast() }
        return (level, text)
    }
    /// How far in, the mark, and the words of a list's item.
    private static func item(_ line: Substring) -> (indent: Int, mark: String, text: String)? {
        let body = start(line)
        let indent = line[..<body.startIndex].reduce(0) { $0 + ($1 == "\t" ? 4 : 1) }
        let digits = body.prefix { $0.isASCII && $0.isNumber }.count
        guard let c = body.dropFirst(digits).first else { return nil }
        let mark: Int
        switch c {
        case "-", "*", "+": if digits == 0 { mark = 1 } else { return nil }
        case ".", ")": if (1...9).contains(digits) { mark = digits + 1 } else { return nil }
        default: return nil
        }
        let rest = body.dropFirst(mark)
        return gap(rest) ? (indent, String(body.prefix(mark)), String(start(rest))) : nil
    }
    private static func rule(_ line: Substring) -> Bool {
        let marks = line.filter { !$0.isWhitespace }
        return marks.count >= 3 && "-*_".contains { m in marks.allSatisfy { $0 == m } }
    }
    private static func bars(_ line: Substring) -> [String] {
        trim(line).trimmingCharacters(in: CharacterSet(charactersIn: "|")).components(separatedBy: "|")
    }
    private static func tableRule(_ line: Substring) -> Bool {
        line.contains("-") && line.contains("|")
            && bars(line).allSatisfy { cell in
                let dashes = trim(cell).trimmingCharacters(in: CharacterSet(charactersIn: ":"))
                return !dashes.isEmpty && dashes.allSatisfy { $0 == "-" }
            }
    }
    private static func fence(_ line: Substring) -> String? { ["```", "~~~"].first { line.hasPrefix($0) } }
    private static func starts(_ line: Substring) -> Bool {
        let t = start(line)
        return fence(t) != nil || t.hasPrefix(">") || heading(t) != nil || item(line) != nil
    }

    public static func spans(_ source: String) -> [Span] {
        var out: [Span] = [], plain = "", rest = Substring(source), before: Character?
        while let c = rest.first {
            if let (after, span) = special(rest, before) {
                if !plain.isEmpty { out.append(Span(plain)) }
                plain = ""
                out.append(span)
                before = rest[..<after].last
                rest = rest[after...]
            } else {
                plain.append(c)
                before = c
                rest = rest.dropFirst()
            }
        }
        if !plain.isEmpty { out.append(Span(plain)) }
        return out
    }
    private static func between(_ s: Substring, _ mark: String) -> (Substring.Index, String)? {
        guard s.hasPrefix(mark) else { return nil }
        let body = s.dropFirst(mark.count)
        guard let end = body.range(of: mark), end.lowerBound > body.startIndex, !body[..<end.lowerBound].contains("\n") else { return nil }
        return (end.upperBound, String(body[..<end.lowerBound]))
    }
    private static func special(_ rest: Substring, _ before: Character?) -> (Substring.Index, Span)? {
        switch rest.first {
        case "`": return between(rest, "`").map { ($0.0, Span($0.1, .code)) }
        case "~":
            guard let (n, t) = between(rest, "~~"), !t.contains("~") else { return nil }
            return (n, Span(t, .gone))
        case "*":
            if let (n, t) = between(rest, "**"), !t.contains("*") { return (n, Span(t, .bold)) }
            func word(_ c: Character?) -> Bool { c.map { $0 == "*" || $0 == "_" || $0.isLetter || $0.isNumber } ?? false }
            guard let (n, t) = between(rest, "*"), t.first?.isWhitespace == false, !word(before), !word(rest[n...].first) else { return nil }
            return (n, Span(t, .italic))
        case "!", "[":
            let image = rest.hasPrefix("![")
            guard image || rest.first == "[" else { return nil }
            let body = rest.dropFirst(image ? 2 : 1)
            guard let end = body.firstIndex(where: { $0 == "]" || $0 == "\n" }), body[end...].hasPrefix("](") else { return nil }
            let text = String(body[..<end]), address = body[end...].dropFirst(2)
            guard let close = address.firstIndex(where: { $0 == ")" || $0 == "\n" }), address[close] == ")" else { return nil }
            let after = address.index(after: close)
            if image {
                return (after, Span(tr("markdown-image-not-loaded", ["alt": text.isEmpty ? tr("markdown-no-description") : text])))
            }
            // A title after the address is not part of it.
            guard let url = address[..<close].split(whereSeparator: \.isWhitespace).first.map(String.init), !text.isEmpty else { return nil }
            if ["https://", "http://"].contains(where: { url.lowercased().hasPrefix($0) && url.count > $0.count }) {
                return (after, Span(text, .link(url)))
            }
            return (after, Span(text == url ? text : tr("markdown-text", ["text": text, "target": url])))
        default: return nil
        }
    }

    public static func blocks(_ source: String) -> [Block] {
        let source = source.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
        var lines = source.split(separator: "\n", omittingEmptySubsequences: false)
        let cut = lines.count > maxLines
        lines = Array(lines.prefix(maxLines))
        func end(_ from: Int, _ stop: (Substring) -> Bool) -> Int { lines.indices.dropFirst(from).first { stop(lines[$0]) } ?? lines.count }
        var out: [Block] = [], i = 0
        while i < lines.count {
            let line = lines[i], trimmed = start(line)
            if trimmed.isEmpty {
                i += 1
            } else if let mark = fence(trimmed) {
                let last = end(i + 1) { start($0).hasPrefix(mark) }
                out.append(.code(language: trim(trimmed.dropFirst(3)), text: lines[min(i + 1, last)..<last].joined(separator: "\n")))
                i = last + 1
            } else if let (level, text) = heading(trimmed) {
                out.append(.heading(level, spans(text)))
                i += 1
            } else if rule(line) {
                out.append(.rule)
                i += 1
            } else if line.contains("|"), i + 1 < lines.count, tableRule(lines[i + 1]) {
                let last = end(i + 2) { !$0.contains("|") }
                out.append(.table(([line] + lines[(i + 2)..<last]).map { bars($0).prefix(12).map { spans(trim($0)) } }))
                i = last
            } else if trimmed.hasPrefix(">") {
                let last = end(i) { !start($0).hasPrefix(">") }
                out.append(.quote(spans(lines[i..<last].map { String(start(start($0).dropFirst())) }.joined(separator: "\n"))))
                i = last
            } else if let found = item(line) {
                let last = end(i + 1) { !($0.hasPrefix("  ") && !trim($0).isEmpty && item($0) == nil && fence(start($0)) == nil) }
                let body = [found.text] + lines[(i + 1)..<last].map { trim($0) }
                out.append(.item(depth: min(6, found.indent / 2), mark: found.mark.count > 1 ? found.mark : "•", text: spans(body.joined(separator: " "))))
                i = last
            } else {
                let last = end(i + 1) { trim($0).isEmpty || starts($0) }
                out.append(.text(spans(lines[i..<last].map { trim($0) }.joined(separator: "\n"))))
                i = last
            }
        }
        if cut { out.append(.note(tr("markdown-long-so-only-first", ["maxLines": maxLines]))) }
        return out
    }
}
