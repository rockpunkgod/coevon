import Foundation

extension SignalEvent {
    public var risk: Bool { ["emptyCatch", "resource", "earlyExit", "untested"].contains(kind) }
}
/// What a kind of event or connection is called.
public func signalKind(_ kind: String) -> String {
    switch kind {
    case "call": tr("graph-call")
    case "http": "HTTP"
    case "state": tr("signals-shared")
    case "read", "write", "emptyCatch", "resource", "earlyExit", "untested", "candidate", "frame", "emit", "on", "publish", "subscribe",
        "api", "request", "page", "event", "topic", "env", "message":
        tr("signals-\(kind.lowercased())")
    default: kind
    }
}
extension SignalNode {
    private var ending: String { (file as NSString).pathExtension }
    /// Whether what goes in and out of it can be recorded.
    public var watchable: Bool { !symbol.isEmpty && ["py", "js", "cjs", "mjs", "ts", "cts", "mts"].contains(ending) }
    /// Whether it can be tried at the edges of what it accepts.
    public var testable: Bool {
        watchable || !symbol.isEmpty && ["c", "h", "cpp", "hpp", "cc", "cxx", "hh", "hxx", "rs"].contains(ending)
    }
    public var name: String { symbol.isEmpty ? "\(fileName(file)) · \(line)" : symbol }
}

private func cut(_ text: String, _ most: Int) -> String { text.count <= most ? text : "…" }

extension ProbeSample {
    private static func said(_ v: JSON) -> String { v["$type"].string == "undefined" ? "undefined" : v.description }
    private var end: String { exception ?? output.map(Self.said) ?? "?" }
    public var display: String { "#\(order) \(input) → \(end)" }
    public var badge: String {
        let args = input.object?.values ?? []
        let start = args.isEmpty ? "()" : args.count == 1 ? Self.said(args[0]) : "(…)"
        return "\(cut(start, 10)) → \(cut(end, 12))"
    }
}
extension BoundaryRun {
    public var summary: String {
        let said = tr("boundary-summary", ["passed": passed, "failed": failed, "review": review, "blocked": blocked])
        return skipped.isEmpty ? said : said + " · " + tr("boundary-skip-count", ["count": skipped.count])
    }
    public var source: String {
        let said = tr("boundary-generator-\(generator)")
        return generator == "agent" ? "\(said) · \(proposals)" : said
    }
}

/// A driver's two whole numbers as the one decimal they stand for.
private func fixed(_ kind: Int, _ whole: Int, _ fraction: Int) -> String {
    let digits = kind == 2 ? 6 : 9, unit = kind == 2 ? 1_000_000 : 1_000_000_000
    let all = abs(whole) * unit + abs(fraction)
    var said = "\(all / unit)." + String(repeating: "0", count: digits - String(all % unit).count) + String(all % unit)
    while said.hasSuffix("0") { said.removeLast() }
    if said.hasSuffix(".") { said.removeLast() }
    return (whole < 0 || fraction < 0) && all != 0 ? "-\(said)" : said
}
private func int(_ v: JSON, _ key: String) -> Int? { v[key].int.flatMap { Int32(exactly: $0) == nil ? nil : $0 } }
private func short(_ text: String) -> String {
    switch text {
    case "-2147483648", "-9223372036854775808": "MIN"
    case "2147483647", "4294967295", "9223372036854775807", "18446744073709551615": "MAX"
    default: cut(text, 9)
    }
}

extension BoundaryCase {
    public var hasFailed: Bool { status == "failed" }
    public var tone: String { status == "failed" ? "danger" : status == "passed" ? "success" : "warn" }

    private static func outcome(_ value: JSON) -> String {
        guard let fields = value.object else { return "—" }
        if let v = fields["value"] {
            if let format = v["format"].string, let a = int(v, "val"), let b = int(v, "val2") {
                switch format {
                case "MICRO": return "\(fixed(2, a, b)) · MICRO(\(a), \(b))"
                case "NANO": return "\(fixed(3, a, b)) · NANO(\(a), \(b))"
                case "FRACTIONAL": return "\(a)/\(b)"
                case "LOG2": return "\(a)/2^\(b)"
                default: break
                }
            }
            return v.description
        }
        if let e = fields["exception"] { return e.word }
        if let k = fields["kind"]?.word { return k == "guarded" ? tr("boundary-guarded") : k }
        return fields["error"].map { tr("boundary-error-\($0.word)") } ?? "—"
    }
    public var basisText: String {
        let said = tr("boundary-basis-\(basis)")
        return evidence.map { "\(said) · \($0)" } ?? said
    }
    private var scale: String? {
        guard let kind = int(input, "scale_type"), kind == 2 || kind == 3 else { return nil }
        if let whole = int(input, "scale"), let fraction = int(input, "scale2") {
            return whole > 0 && fraction < 0 ? nil : fixed(kind, whole, fraction)
        }
        guard let a = int(input, "val"), let b = int(input, "val2"), let n = int(input, "numerator"), let d = int(input, "denominator") else { return nil }
        return "\(fixed(kind, a, b)) × \(n)/\(d)"
    }
    public var details: String {
        "\(tr("boundary-input"))  \(input)\n\(scale.map { "IIO  \($0)\n" } ?? "")\(tr("boundary-expected"))  \(Self.outcome(expected))\n"
            + "\(tr("boundary-actual"))  \(Self.outcome(actual))"
    }
    public var badge: String {
        func brief(_ v: JSON) -> String { short(Self.outcome(v).components(separatedBy: " · ")[0]) }
        let args = (input.object?.values ?? []).map { short($0.description) }
        let given = scale.map { short($0.replacingOccurrences(of: " ", with: "")) } ?? (args.count > 2 ? "(…)" : args.joined(separator: ", "))
        if let issue, ["divzero", "overflow", "shift", "nullaccess", "panic"].contains(issue) { return "\(given)  →  \(tr("boundary-\(issue)"))" }
        return "\(given)  →  \(brief(expected)) ≠ \(brief(actual))"
    }
}

/// Coevon's own reading of the code behind the map: risks, call and exception paths, recorded values and boundary cases. It
/// belongs to one map revision and is never written to disk.
public struct SignalOverlay {
    public struct Link {
        public let from: String
        public let to: String
        public let kind: String
    }
    /// Another one whenever something is added to it.
    public private(set) var serial = UUID()
    public let report: SignalReport
    private var at: [Int: Int] = [:]
    public private(set) var steps: [String: [Int]] = [:]
    public private(set) var links: [Link] = []
    public private(set) var values: [Int: [ProbeSample]] = [:]
    public private(set) var missed = Set<Int>()
    public private(set) var run: ProbeRun?
    public private(set) var boundary: BoundaryRun?
    public private(set) var checks: [Int: [BoundaryCase]] = [:]
    public private(set) var skipped = Set<Int>()
    public private(set) var boundaryFocus: String?

    public init(_ report: SignalReport) {
        self.report = report
        for (i, n) in report.nodes.enumerated() {
            at[n.id] = i
            for s in n.steps { steps[s, default: []].append(n.id) }
        }
        for e in report.edges {
            // A shared file never becomes a complete graph of unrelated steps.
            if let a = node(e.from)?.steps, let b = node(e.to)?.steps, a.count == 1, b.count == 1, a[0] != b[0] {
                links.append(Link(from: a[0], to: b[0], kind: e.kind))
            }
        }
    }
    public func node(_ id: Int) -> SignalNode? { at[id].map { report.nodes[$0] } }
    public func nodes(of step: String) -> [SignalNode] { (steps[step] ?? []).compactMap(node) }
    public mutating func attach(_ run: ProbeRun, targets: [Int]) {
        serial = UUID()
        values = [:]
        missed = Set(run.missing.filter(targets.indices.contains).map { targets[$0] })
        for s in run.samples where targets.indices.contains(s.target) { values[targets[s.target], default: []].append(s) }
        self.run = run
    }
    public mutating func attach(_ run: BoundaryRun, targets: [Int]) {
        serial = UUID()
        checks = [:]
        boundaryFocus = nil
        skipped = Set(run.skipped.filter(targets.indices.contains).map { targets[$0] })
        func order(_ c: BoundaryCase) -> Int { (c.hasFailed ? 0 : 2) + (c.basis == "checked" ? 1 : 0) }
        for k in 0..<4 {
            for c in run.cases where order(c) == k && targets.indices.contains(c.target) {
                let id = targets[c.target]
                checks[id, default: []].append(c)
                if c.hasFailed, boundaryFocus == nil { boundaryFocus = node(id)?.steps.first }
            }
        }
        boundary = run
    }
}
