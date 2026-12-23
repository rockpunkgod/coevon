// How things look, by name. Colours come from the system, so they follow light, dark, the person's accent and more contrast.

import AppKit
import CoevonCore

/// A colour by what it means.
enum Hue: Equatable {
    case text, quiet, accent, onAccent, success, warn, danger, card, window, edge
    /// The map's own colours for a state, and for a lane.
    case tone(String), lane(Int)
    case rgb(Int)
}

@MainActor var isDark: Bool { NSApplication.shared.effectiveAppearance.name.rawValue.contains("Dark") }

@MainActor func palette() -> Palette {
    let accent = Tint(.accent).ink
    var words = accent
    if isDark {
        // The system's blue is as dark as the cards; words in it are lightened to be read.
        func lighter(_ c: UInt8) -> UInt8 { c + UInt8(Double(255 - c) * 0.45) }
        (words.r, words.g, words.b) = (lighter(words.r), lighter(words.g), lighter(words.b))
    }
    return Palette(dark: isDark, accent: accent, accentText: words)
}

extension Ink {
    /// A colour of the map as AppKit has it.
    var color: NSColor {
        NSColor(srgbRed: CGFloat(r) / 255, green: CGFloat(g) / 255, blue: CGFloat(b) / 255, alpha: CGFloat(a) / 255)
    }
}

@MainActor struct Tint: Equatable {
    var hue: Hue
    var opacity: CGFloat
    nonisolated init(_ hue: Hue, _ opacity: CGFloat = 1) { (self.hue, self.opacity) = (hue, opacity) }

    var color: NSColor {
        let c: NSColor
        switch hue {
        case .text: c = .labelColor
        case .quiet: c = .secondaryLabelColor
        case .accent: c = .controlAccentColor
        case .onAccent: c = .alternateSelectedControlTextColor
        case .success: c = .systemGreen
        case .warn: c = .systemOrange
        case .danger: c = .systemRed
        case .card: c = .controlBackgroundColor
        case .window: c = .windowBackgroundColor
        case .edge: c = .separatorColor
        case .tone(let t): c = palette().tone(t).color
        case .lane(let n): c = palette().lane(n).color
        case .rgb(let v): c = Ink(v).color
        }
        return opacity < 1 ? c.withAlphaComponent(opacity) : c
    }
    /// The same colour as the map draws it.
    var ink: Ink {
        guard let c = color.usingColorSpace(.sRGB) else { return Ink(0) }
        func part(_ v: CGFloat) -> UInt8 { UInt8(min(255, max(0, (v * 255).rounded()))) }
        return Ink(r: part(c.redComponent), g: part(c.greenComponent), b: part(c.blueComponent), a: part(c.alphaComponent))
    }
}

struct Edges: Equatable {
    var top: CGFloat = 0, right: CGFloat = 0, bottom: CGFloat = 0, left: CGFloat = 0
    var across: CGFloat { left + right }
    var down: CGFloat { top + bottom }

    static func all(_ p: CGFloat) -> Edges { Edges(top: p, right: p, bottom: p, left: p) }
    static func pad(_ y: CGFloat, _ x: CGFloat) -> Edges { Edges(top: y, right: x, bottom: y, left: x) }
}

struct Style: Equatable {
    struct Line: Equatable {
        var tint: Tint
        var width: CGFloat = 1
    }
    var pad = Edges()
    var radius: CGFloat = 0
    var fill: Tint?
    var hover: Tint?
    /// A line just inside the edge.
    var line: Line?
    var least = CGSize.zero
    var ink: Tint?
    var size: CGFloat?
    var weight: Int?
    var mono = false
    /// Thrown on what is behind it.
    var shadow = false

    init(_ classes: [String] = []) { classes.forEach { wear($0) } }

    private static func hue(of tone: some StringProtocol) -> Hue {
        switch tone {
        case "reading": return .tone("reading")
        case "modified": return .tone("modified")
        case "pending": return .tone("pending")
        case "returned", "failed", "undetermined", "red": return .tone("failed")
        case "question", "stale": return .tone("question")
        case "green": return .tone("green")
        case "accent": return .accent
        case "success": return .success
        case "warn": return .warn
        case "danger": return .danger
        default: return .quiet
        }
    }

    private mutating func shape(_ pad: Edges, _ radius: CGFloat, fill: Tint? = nil, line: Tint? = nil, hover: Tint? = nil) {
        (self.pad, self.radius) = (pad, radius)
        if let fill { self.fill = fill }
        if let line { self.line = Line(tint: line) }
        if let hover { self.hover = hover }
    }

    /// Adds what a name stands for.
    private mutating func wear(_ name: String) {
        switch name {
        case "small": size = 11
        case "dim-label": ink = Tint(.quiet)
        case "accent": ink = Tint(.accent)
        case "success": ink = Tint(.success)
        case "warning": ink = Tint(.warn)
        case "error": ink = Tint(.danger)
        case "heading": weight = 600
        case "title-4": (size, weight) = (15, 600)
        case "title-3": (size, weight) = (17, 600)
        case "title-2": (size, weight) = (20, 700)
        case "monospace": mono = true
        case "tag":
            shape(.pad(2, 8), 99)
            (size, weight) = (10.5, 600)
        case "count":
            shape(.pad(1, 7), 99, fill: Tint(.accent))
            (size, weight, ink) = (10.5, 600, Tint(.onAccent))
        case "badge":
            shape(.pad(1, 8), 99)
            (size, weight, ink) = (10.5, 600, Tint(.window))
        case "ringed":
            let c = Tint(fill?.hue ?? .quiet)
            (fill, ink, line) = (nil, c, Line(tint: c))
        case "id-chip": shape(.pad(4, 9), 6, fill: Tint(.text, 0.08))
        case "card": shape(pad, 10, fill: Tint(.card), line: Tint(.edge))
        case "padded": pad = .all(14)
        case "inset": shape(.all(12), 8, fill: Tint(.text, 0.045))
        case "area": shape(pad, 6, fill: Tint(.text, 0.04), line: Tint(.edge))
        case "quiet-link": (pad, ink) = (.pad(2, 4), Tint(.accent))
        case "bare": pad = .all(0)
        case "flat": (radius, hover) = (6, Tint(.text, 0.07))
        case "row-body": shape(.pad(8, 12), 8)
        case "row-button": shape(.pad(8, 12), 8, hover: Tint(.text, 0.06))
        case "picked": fill = Tint(.accent, 0.2)
        case "strip": pad = .pad(4, 12)
        case "status": pad = .pad(2, 10)
        case "floating":
            shape(.pad(6, 10), 12, fill: Tint(.window), line: Tint(.edge))
            shadow = true
        case "function": pad = .pad(10, 12)
        case "center": line = Line(tint: Tint(.accent), width: 2)
        case "changed": line = Line(tint: Tint(.tone("modified")), width: 2)
        case "banner": shape(.pad(12, 14), 10, fill: Tint(.text, 0.05))
        case "section-head": shape(.pad(10, 14), 10, hover: Tint(.text, 0.05))
        case "section-body": pad = Edges(top: 12, right: 14, bottom: 14, left: 14)
        case "member": shape(.all(12), 9, fill: Tint(.card), line: Tint(.edge), hover: Tint(.text, 0.05))
        case "route": shape(.pad(3, 10), 99, fill: Tint(.window), line: Tint(.edge), hover: Tint(.text, 0.05))
        case "chosen": line = Line(tint: Tint(.accent), width: 2)
        case "item-chip":
            shape(.pad(0, 8), 8, fill: Tint(.text, 0.13), hover: Tint(.text, 0.06))
            least = CGSize(width: 28, height: 40)
        case "interface": (fill, ink) = (Tint(.accent, 0.16), Tint(.accent))
        case "plain": (fill, ink) = (Tint(.text, 0.08), Tint(.quiet))
        case "composer": shape(.all(8), 10, fill: Tint(.card), line: Tint(.edge))
        case "said": shape(.pad(8, 12), 12, fill: Tint(.accent, 0.16))
        case "part-free": line = Line(tint: Tint(.success), width: 2)
        case "part-held": line = Line(tint: Tint(.warn), width: 2)
        case "line": (radius, hover) = (8, Tint(.text, 0.045))
        case "now": fill = Tint(.accent, 0.2)
        case "lit": fill = Tint(.accent, 0.24)
        case "repo-blue": ink = Tint(.lane(0))
        case "repo-purple": ink = Tint(.lane(1))
        case "repo-teal": ink = Tint(.lane(2))
        case "repo-orange": ink = Tint(.lane(3))
        case "repo-pink": ink = Tint(.lane(4))
        case "repo-green": ink = Tint(.lane(5))
        case "repo-brown": ink = Tint(.rgb(0x986a44))
        case "repo-gray": ink = Tint(.quiet)
        default: wearFamily(name)
        }
    }

    /// Names that end in a tone or a number.
    private mutating func wearFamily(_ name: String) {
        guard let cut = name.firstIndex(of: "-") else { return }
        let rest = name[name.index(after: cut)...]
        let hue = Self.hue(of: rest)
        switch (name[..<cut], rest) {
        case ("tag", "neutral"): fill = Tint(.text, 0.09)
        case ("tag", _): (fill, ink) = (Tint(hue, 0.17), Tint(hue))
        case ("tone", "none"): (fill, ink) = (nil, Tint(.quiet))
        case ("tone", "green"): (fill, ink) = (Tint(hue, 0.16), Tint(hue))
        case ("tone", "accent"): (fill, ink) = (Tint(.accent), Tint(.onAccent))
        case ("tone", _): fill = Tint(hue)
        case ("run", _): (fill, line) = (Tint(hue, 0.11), Line(tint: Tint(hue), width: hue == .tone("failed") ? 2 : 1))
        case ("banner", "neutral"): break
        case ("banner", _): fill = Tint(hue, 0.13)
        case ("lane", _): if let n = Int(rest) { ink = Tint(.lane(n)) }
        default: break
        }
    }
}

/// What words are written in.
struct Lettering: Equatable {
    var ink = Tint(.text)
    var size: CGFloat = 13
    var weight = 400
    var mono = false

    var font: NSFont { .coevon(size, weight, mono: mono) }
}

extension NSFont {
    static func weight(_ w: Int) -> NSFont.Weight {
        switch w {
        case 700...: return .bold
        case 600...: return .semibold
        case 500...: return .medium
        default: return .regular
        }
    }
    static func coevon(_ size: CGFloat, _ w: Int = 400, mono: Bool = false) -> NSFont {
        mono ? .monospacedSystemFont(ofSize: size, weight: weight(w)) : .systemFont(ofSize: size, weight: weight(w))
    }
}
