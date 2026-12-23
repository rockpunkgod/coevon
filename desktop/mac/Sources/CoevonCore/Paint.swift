import Foundation

/// What a drawing is made of. The window draws these with AppKit's graphics and fonts.
public struct Pt: Equatable {
    public var x = 0.0
    public var y = 0.0
    public init(_ x: Double = 0, _ y: Double = 0) { (self.x, self.y) = (x, y) }
}
public struct Box: Equatable {
    public var x = 0.0
    public var y = 0.0
    public var w = 0.0
    public var h = 0.0
    public init() {}
    public init(_ x: Double, _ y: Double, _ w: Double, _ h: Double) { (self.x, self.y, self.w, self.h) = (x, y, max(0, w), max(0, h)) }
    public var right: Double { x + w }
    public var bottom: Double { y + h }
    public var mid: Pt { Pt(x + w / 2, y + h / 2) }
    public func has(_ p: Pt) -> Bool { p.x >= x && p.x <= right && p.y >= y && p.y <= bottom }
    public func grow(_ by: Double) -> Box { Box(x - by, y - by, w + by * 2, h + by * 2) }
}

public struct Ink: Equatable {
    public var r: UInt8 = 0
    public var g: UInt8 = 0
    public var b: UInt8 = 0
    public var a: UInt8 = 255
    public init(_ hex: Int) {
        r = UInt8(hex >> 16 & 255)
        g = UInt8(hex >> 8 & 255)
        b = UInt8(hex & 255)
    }
    public init(r: UInt8, g: UInt8, b: UInt8, a: UInt8) { (self.r, self.g, self.b, self.a) = (r, g, b, a) }
    public func alpha(_ a: UInt8) -> Ink { Ink(r: r, g: g, b: b, a: a) }
    public func fade(_ k: Double) -> Ink { alpha(UInt8(min(255, max(0, Double(a) * k)))) }
    public func mix(_ to: Ink, _ t: Double) -> Ink {
        let t = min(1, max(0, t))
        func m(_ a: UInt8, _ b: UInt8) -> UInt8 { UInt8(Double(a) + (Double(b) - Double(a)) * t) }
        return Ink(r: m(r, to.r), g: m(g, to.g), b: m(b, to.b), a: m(a, to.a))
    }
}

public struct Type: Hashable {
    public var size: Double
    public var weight: Int
    public var center = false
    public var wrap = false
    public init(_ size: Double, _ weight: Int = 400, center: Bool = false, wrap: Bool = false) {
        self.size = (size * 2).rounded() / 2
        (self.weight, self.center, self.wrap) = (weight, center, wrap)
    }
}

/// The small pictures a drawing uses, by what they mean.
public enum Icon: String, CaseIterable {
    case reading, modified, pending, returned, failed, undetermined, question, passed, expired, person, speech, evidence, play, document, stop
    case unknown, mail, data, window, web, service, motor, remote, rotate, camera, clock, gear, link
}

public protocol Painter {
    func fillRound(_ r: Box, _ radius: Double, _ c: Ink)
    func strokeRound(_ r: Box, _ radius: Double, _ c: Ink, _ width: Double, dash: Bool)
    func fillCircle(_ at: Pt, _ radius: Double, _ c: Ink)
    func strokeCircle(_ at: Pt, _ radius: Double, _ c: Ink, _ width: Double)
    /// A line through the points, its corners rounded.
    func path(_ points: [Pt], _ radius: Double, _ c: Ink, _ width: Double, dash: Bool)
    func polygon(_ points: [Pt], _ c: Ink)
    /// Text centred up and down in the box, cut with an ellipsis where it does not fit.
    func text(_ words: String, _ r: Box, _ c: Ink, _ type: Type)
    func icon(_ icon: Icon, _ r: Box, _ size: Double, _ c: Ink)
    func width(_ words: String, _ type: Type) -> Double
    /// How wide and how tall the text gets when it wraps at a width.
    func wrapped(_ words: String, _ type: Type, _ width: Double) -> (w: Double, h: Double)
    /// The dotted paper under the map.
    func dots(_ r: Box, from: Pt, step: Double, radius: Double, _ c: Ink)
}

public struct Palette {
    public let dark: Bool
    public let text1, text2, text3, onAccent, card, cardRaised, cardStroke, divider, subtle, subtleHover: Ink
    public let accent, accentText, accentSoft, accentFaint, line, lineStrong, loop, link, exit, ok, focus: Ink
    private let lanes: [Ink]

    /// `accent` and `accentText` are the system's own; everything else keeps the meaning it has in every window.
    public init(dark: Bool, accent: Ink, accentText: Ink) {
        let ink = Ink(dark ? 0xFFFFFF : 0)
        func pick(_ d: UInt8, _ l: UInt8) -> UInt8 { dark ? d : l }
        self.dark = dark
        self.accent = accent
        self.accentText = accentText
        text1 = ink.alpha(pick(0xFF, 0xE4))
        text2 = ink.alpha(pick(0xC5, 0x9E))
        text3 = ink.alpha(pick(0x87, 0x72))
        onAccent = Ink(dark ? 0 : 0xFFFFFF)
        card = Ink(dark ? 0x36363A : 0xFFFFFF)
        cardRaised = dark ? Ink(0x3C3C41).alpha(0xF5) : Ink(0xFFFFFF)
        cardStroke = ink.alpha(0x14)
        divider = ink.alpha(pick(0x15, 0x0F))
        subtle = ink.alpha(pick(6, 4))
        subtleHover = ink.alpha(pick(0x0F, 9))
        accentSoft = accent.alpha(pick(0x40, 0x30))
        accentFaint = accent.alpha(pick(0x1C, 0x14))
        line = ink.alpha(pick(0x4A, 0x40))
        lineStrong = ink.alpha(pick(0x9A, 0x90))
        loop = Ink(dark ? 0xF7A85C : 0xC25E00)
        link = Ink(dark ? 0xB99CF8 : 0x6B45C9)
        exit = Ink(dark ? 0xFF99A4 : 0xC42B1C)
        ok = Ink(dark ? 0x6CCB5F : 0x0F7B0F)
        focus = ink
        lanes = (dark ? [0x60CDFF, 0xB99CF8, 0x5ED6B4, 0xF7A85C, 0xF28CB5, 0xA9D96C] : [0x0067C0, 0x7A4FD1, 0x0B7A63, 0xBC5A00, 0xB4236A, 0x4A7C1C])
            .map(Ink.init)
    }
    public func lane(_ slot: Int) -> Ink { lanes[slot % lanes.count] }
    public func laneSoft(_ slot: Int) -> Ink { lane(slot).alpha(dark ? 0x30 : 0x1E) }
    public func how(_ how: String) -> Ink {
        switch how {
        case "收", "读", "中断": Ink(dark ? 0x5ED6B4 : 0x0B7A63)
        case "写": Ink(dark ? 0xF7A85C : 0xBC5A00)
        case "配置": text3
        default: Ink(dark ? 0x9AC8FF : 0x2B5CA8)
        }
    }
    /// The colour of a state in an agent's work.
    public func tone(_ kind: String) -> Ink {
        switch kind {
        case "reading": Ink(dark ? 0x60CDFF : 0x005FB8)
        case "modified": Ink(dark ? 0xF7A85C : 0xBC5A00)
        case "pending": Ink(dark ? 0xB99CF8 : 0x6B45C9)
        case "returned", "failed", "undetermined", "red": Ink(dark ? 0xFF99A4 : 0xC42B1C)
        case "green": Ink(dark ? 0x6CCB5F : 0x0F7B0F)
        case "stale", "question": Ink(dark ? 0xFCE100 : 0x9D5D00)
        case "proposal": Ink(dark ? 0x5ED6B4 : 0x0B7A63)
        default: Ink(dark ? 0xFFFFFF : 0)
        }
    }
}

/// Fast at first, then settling: 0 to 1.
public func decelerate(_ t: Double) -> Double {
    // The curve through (0,0), (0,0), (0,1), (1,1): x is u³, y is 3(1-u)u² + u³.
    let u = cbrt(min(1, max(0, t)))
    return 3 * (1 - u) * u * u + u * u * u
}
