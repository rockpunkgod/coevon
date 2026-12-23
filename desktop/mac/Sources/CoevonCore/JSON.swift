import Foundation

/// A dictionary that keeps the order things were written in, as the map file has it.
public struct Ordered<Value> {
    public private(set) var keys: [String] = []
    private var at: [String: Value] = [:]
    public init() {}
    public init(_ pairs: [(String, Value)]) {
        for (k, v) in pairs { self[k] = v }
    }
    public subscript(key: String) -> Value? {
        get { at[key] }
        set {
            if let newValue {
                if at.updateValue(newValue, forKey: key) == nil { keys.append(key) }
            } else if at.removeValue(forKey: key) != nil {
                keys.removeAll { $0 == key }
            }
        }
    }
    public subscript(key: String, default value: @autoclosure () -> Value) -> Value {
        get { at[key] ?? value() }
        set { self[key] = newValue }
    }
    public var values: [Value] { keys.map { at[$0]! } }
    public var isEmpty: Bool { keys.isEmpty }
    public var count: Int { keys.count }
    public func has(_ key: String) -> Bool { at[key] != nil }
}
extension Ordered: CustomStringConvertible {
    /// In its own order, so that equal ones read the same.
    public var description: String { "[" + keys.map { "\($0): \(at[$0]!)" }.joined(separator: ", ") + "]" }
}
extension Ordered: Sequence {
    public func makeIterator() -> AnyIterator<(key: String, value: Value)> {
        var i = 0
        return AnyIterator {
            guard i < keys.count else { return nil }
            defer { i += 1 }
            return (keys[i], at[keys[i]]!)
        }
    }
}
extension Ordered: Equatable where Value: Equatable {}
extension Ordered: ExpressibleByDictionaryLiteral {
    public init(dictionaryLiteral elements: (String, Value)...) { self.init(elements) }
}

public enum JSON: Equatable {
    case null
    case bool(Bool)
    case int(Int)
    case double(Double)
    case string(String)
    case array([JSON])
    case object(Ordered<JSON>)
}

extension JSON: ExpressibleByStringLiteral, ExpressibleByBooleanLiteral, ExpressibleByIntegerLiteral, ExpressibleByNilLiteral,
    ExpressibleByArrayLiteral, ExpressibleByDictionaryLiteral, ExpressibleByStringInterpolation
{
    public init(stringLiteral value: String) { self = .string(value) }
    public init(booleanLiteral value: Bool) { self = .bool(value) }
    public init(integerLiteral value: Int) { self = .int(value) }
    public init(nilLiteral: ()) { self = .null }
    public init(arrayLiteral elements: JSON...) { self = .array(elements) }
    public init(dictionaryLiteral elements: (String, JSON)...) { self = .object(Ordered(elements)) }

    public init(_ value: String?) { self = value.map(JSON.string) ?? .null }
    public init(_ value: Int?) { self = value.map(JSON.int) ?? .null }
    public init(_ value: Bool) { self = .bool(value) }
    public init(_ value: Double) { self = .double(value) }
    public init(_ value: [String]) { self = .array(value.map(JSON.string)) }
    public init(_ value: [JSON]) { self = .array(value) }
}

extension JSON {
    public var isNull: Bool { self == .null }
    public var string: String? { if case .string(let s) = self { s } else { nil } }
    public var bool: Bool? { if case .bool(let b) = self { b } else { nil } }
    public var int: Int? { if case .int(let n) = self { n } else { nil } }
    public var number: Double? {
        switch self {
        case .int(let n): Double(n)
        case .double(let n): n
        default: nil
        }
    }
    public var array: [JSON]? { if case .array(let a) = self { a } else { nil } }
    public var object: Ordered<JSON>? { if case .object(let o) = self { o } else { nil } }

    /// A field by the name it was written with; null when it is not there.
    public subscript(key: String) -> JSON {
        get { object?[key] ?? .null }
        set {
            var o = object ?? Ordered()
            o[key] = newValue
            self = .object(o)
        }
    }
    public subscript(index: Int) -> JSON {
        guard let a = array, a.indices.contains(index) else { return .null }
        return a[index]
    }
    /// The words under a key; nothing when something else stands there.
    public func text(_ key: String) -> String { self[key].string ?? "" }
    public func strings(_ key: String) -> [String] { (self[key].array ?? []).compactMap(\.string) }
    /// A word, or whatever stands in its place as it was written.
    public var word: String {
        switch self {
        case .string(let s): s
        case .null: ""
        default: description
        }
    }
    public var truthy: Bool {
        switch self {
        case .null: false
        case .bool(let b): b
        case .int(let n): n != 0
        case .double(let n): n != 0
        case .string(let s): !s.isEmpty
        case .array(let a): !a.isEmpty
        case .object(let o): !o.isEmpty
        }
    }
}

// MARK: - Reading and writing

extension JSON: CustomStringConvertible {
    public var description: String {
        var out = ""
        write(&out, indent: nil)
        return out
    }
    public var pretty: String {
        var out = ""
        write(&out, indent: 0)
        return out
    }
    private func write(_ out: inout String, indent: Int?) {
        func list<T>(_ open: String, _ close: String, _ items: [T], _ each: (T, Int?) -> Void) {
            guard !items.isEmpty else { return out += open + close }
            let inner = indent.map { $0 + 1 }
            out += open
            for (i, item) in items.enumerated() {
                if i > 0 { out += "," }
                if let inner { out += "\n" + String(repeating: "  ", count: inner) }
                each(item, inner)
            }
            if let indent { out += "\n" + String(repeating: "  ", count: indent) }
            out += close
        }
        switch self {
        case .null: out += "null"
        case .bool(let b): out += b ? "true" : "false"
        case .int(let n): out += String(n)
        case .double(let n): out += n.isFinite ? "\(n)" : "null"
        case .string(let s): JSON.quote(s, &out)
        case .array(let a): list("[", "]", a) { $0.write(&out, indent: $1) }
        case .object(let o):
            list("{", "}", o.keys) { key, inner in
                JSON.quote(key, &out)
                out += indent == nil ? ":" : ": "
                o[key]!.write(&out, indent: inner)
            }
        }
    }
    private static func quote(_ s: String, _ out: inout String) {
        out += "\""
        for c in s.unicodeScalars {
            switch c {
            case "\"": out += "\\\""
            case "\\": out += "\\\\"
            case "\n": out += "\\n"
            case "\r": out += "\\r"
            case "\t": out += "\\t"
            case "\u{8}": out += "\\b"
            case "\u{c}": out += "\\f"
            case _ where c.value < 0x20: out += String(format: "\\u%04x", c.value)
            default: out.unicodeScalars.append(c)
            }
        }
        out += "\""
    }

    public init?(parsing text: String) { self.init(parsing: Data(text.utf8)) }
    /// Nothing when it is not whole.
    public init?(parsing data: Data) {
        let read: JSON? = data.withUnsafeBytes { raw in
            var reader = Reader(bytes: raw.bindMemory(to: UInt8.self))
            guard let value = reader.value(0) else { return nil }
            reader.space()
            return reader.at == reader.bytes.count ? value : nil
        }
        guard let read else { return nil }
        self = read
    }
}

private struct Reader {
    let bytes: UnsafeBufferPointer<UInt8>
    var at = 0

    mutating func space() {
        while at < bytes.count, [0x20, 0x0A, 0x0D, 0x09].contains(bytes[at]) { at += 1 }
    }
    private mutating func take(_ byte: UInt8) -> Bool {
        guard at < bytes.count, bytes[at] == byte else { return false }
        at += 1
        return true
    }
    private mutating func word(_ word: StaticString, _ value: JSON) -> JSON? {
        let n = word.utf8CodeUnitCount
        guard at + n <= bytes.count, (0..<n).allSatisfy({ bytes[at + $0] == word.utf8Start[$0] }) else { return nil }
        at += n
        return value
    }
    mutating func value(_ depth: Int) -> JSON? {
        space()
        guard at < bytes.count, depth < 200 else { return nil }
        switch bytes[at] {
        case UInt8(ascii: "{"):
            at += 1
            var o = Ordered<JSON>()
            space()
            if take(UInt8(ascii: "}")) { return .object(o) }
            while true {
                space()
                guard let key = string() else { return nil }
                space()
                guard take(UInt8(ascii: ":")), let v = value(depth + 1) else { return nil }
                o[key] = v
                space()
                if take(UInt8(ascii: "}")) { return .object(o) }
                guard take(UInt8(ascii: ",")) else { return nil }
            }
        case UInt8(ascii: "["):
            at += 1
            var a: [JSON] = []
            space()
            if take(UInt8(ascii: "]")) { return .array(a) }
            while true {
                guard let v = value(depth + 1) else { return nil }
                a.append(v)
                space()
                if take(UInt8(ascii: "]")) { return .array(a) }
                guard take(UInt8(ascii: ",")) else { return nil }
            }
        case UInt8(ascii: "\""): return string().map(JSON.string)
        case UInt8(ascii: "t"): return word("true", .bool(true))
        case UInt8(ascii: "f"): return word("false", .bool(false))
        case UInt8(ascii: "n"): return word("null", .null)
        default: return number()
        }
    }
    private mutating func number() -> JSON? {
        let from = at
        var whole = true
        while at < bytes.count {
            switch bytes[at] {
            case UInt8(ascii: "0")...UInt8(ascii: "9"), UInt8(ascii: "-"), UInt8(ascii: "+"): break
            case UInt8(ascii: "."), UInt8(ascii: "e"), UInt8(ascii: "E"): whole = false
            default:
                return JSON.number(bytes[from..<at], whole)
            }
            at += 1
        }
        return JSON.number(bytes[from..<at], whole)
    }
    private mutating func string() -> String? {
        guard take(UInt8(ascii: "\"")) else { return nil }
        let from = at
        while at < bytes.count, bytes[at] != UInt8(ascii: "\""), bytes[at] != UInt8(ascii: "\\") { at += 1 }
        guard at < bytes.count else { return nil }
        if bytes[at] == UInt8(ascii: "\"") {
            defer { at += 1 }
            return String(decoding: bytes[from..<at], as: UTF8.self)
        }
        var out = Array(bytes[from..<at])
        while at < bytes.count {
            let b = bytes[at]
            at += 1
            if b == UInt8(ascii: "\"") { return String(decoding: out, as: UTF8.self) }
            guard b == UInt8(ascii: "\\") else {
                out.append(b)
                continue
            }
            guard at < bytes.count else { return nil }
            let e = bytes[at]
            at += 1
            switch e {
            case UInt8(ascii: "n"): out.append(0x0A)
            case UInt8(ascii: "t"): out.append(0x09)
            case UInt8(ascii: "r"): out.append(0x0D)
            case UInt8(ascii: "b"): out.append(0x08)
            case UInt8(ascii: "f"): out.append(0x0C)
            case UInt8(ascii: "u"):
                guard var code = hex() else { return nil }
                if (0xD800..<0xDC00).contains(code), at + 1 < bytes.count, bytes[at] == UInt8(ascii: "\\"), bytes[at + 1] == UInt8(ascii: "u") {
                    at += 2
                    guard let low = hex() else { return nil }
                    code = 0x10000 + (code - 0xD800) << 10 + (low &- 0xDC00) & 0x3FF
                }
                out.append(contentsOf: String(Unicode.Scalar(code).map(Character.init) ?? "\u{FFFD}").utf8)
            default: out.append(e)
            }
        }
        return nil
    }
    private mutating func hex() -> UInt32? {
        guard at + 4 <= bytes.count else { return nil }
        defer { at += 4 }
        return UInt32(String(decoding: bytes[at..<at + 4], as: UTF8.self), radix: 16)
    }
}
extension JSON {
    fileprivate static func number(_ bytes: Slice<UnsafeBufferPointer<UInt8>>, _ whole: Bool) -> JSON? {
        let words = String(decoding: bytes, as: UTF8.self)
        if whole, let n = Int(words) { return .int(n) }
        return Double(words).map(JSON.double)
    }
}

// MARK: - Into plain values

/// What can be read from the engine's JSON. Every field may be missing, null or written loosely (a number where a word is
/// expected, one word where a list is), since a map is a file people edit by hand.
public protocol Readable {
    init(_ json: JSON)
}
/// A struct of the engine's, all of whose fields have a value from the start.
public protocol Record: Readable, Equatable {
    init()
}

extension JSON: Readable {
    public init(_ json: JSON) { self = json }
}
extension String: Readable {
    public init(_ json: JSON) { self = json.word }
}
extension Bool: Readable {
    public init(_ json: JSON) { self = json.bool ?? false }
}
extension Double: Readable {
    public init(_ json: JSON) { self = json.number ?? json.string.flatMap(Double.init) ?? 0 }
}
extension Int: Readable {
    public init(_ json: JSON) { self = json.number.map { Int(exactly: $0.rounded(.towardZero)) ?? 0 } ?? json.string.flatMap { Int($0) } ?? 0 }
}
extension Optional: Readable where Wrapped: Readable {
    public init(_ json: JSON) { self = json.isNull ? nil : Wrapped(json) }
}
extension Array: Readable where Element: Readable {
    public init(_ json: JSON) {
        switch json {
        case .array(let a): self = a.map { Element($0) }
        case .string: self = [Element(json)]
        default: self = []
        }
    }
}
extension Ordered: Readable where Value: Readable {
    public init(_ json: JSON) { self.init((json.object.map(Array.init) ?? []).map { ($0.key, Value($0.value)) }) }
}

extension JSON {
    /// The field under its own name, or under the same name written `likeThis`.
    public func at<T: Readable>(_ name: String) -> T {
        guard let o = object else { return T(.null) }
        if let v = o[name] { return T(v) }
        guard name.contains("_") else { return T(.null) }
        return T(o[JSON.camel(name)] ?? .null)
    }
    static func camel(_ name: String) -> String {
        var out = "", up = false
        for c in name {
            if c == "_" {
                up = true
            } else {
                out += up ? c.uppercased() : String(c)
                up = false
            }
        }
        return out
    }
}
