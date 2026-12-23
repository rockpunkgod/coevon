// Words and pictures.

import AppKit
import CoevonCore

/// The program starts in Arabic: the system lays its own parts of the window out from right to left as well. It reads this
/// once, so a change to or from Arabic turns the window round when Coevon is opened again.
@MainActor enum Mirror {
    private(set) static var isOn = false
    static func turnOn() {
        isOn = true
        // Beside what the program was started with, which goes before anything the system or the person has set.
        let own = UserDefaults.standard
        var all = own.volatileDomain(forName: UserDefaults.argumentDomain)
        all["AppleTextDirection"] = true
        all["NSForceRightToLeftWritingDirection"] = true
        own.setVolatileDomain(all, forName: UserDefaults.argumentDomain)
    }
}
extension CGRect {
    /// The same place counted from the side where lines start.
    @MainActor func mirrored(in all: CGRect) -> CGRect {
        Mirror.isOn ? CGRect(all.minX + all.maxX - maxX, minY, width, height) : self
    }
}

/// Part of a line that looks different from the rest.
struct Run: Equatable {
    var words = ""
    var bold = false, italic = false, mono = false, gone = false
    var link: String?
    var ink: Tint?
    var back: Tint?
    init(_ words: String, bold: Bool = false, italic: Bool = false, mono: Bool = false, ink: Tint? = nil, back: Tint? = nil) {
        (self.words, self.bold, self.italic, self.mono, self.ink, self.back) = (words, bold, italic, mono, ink, back)
    }
}
extension NSAttributedString {
    @MainActor static func rich(_ runs: [Run], _ l: Lettering, centered: Bool = false) -> NSAttributedString {
        let all = NSMutableAttributedString()
        let para = NSMutableParagraphStyle()
        para.lineBreakMode = .byWordWrapping
        if centered { para.alignment = .center }
        for r in runs {
            var font = NSFont.coevon(l.size, r.bold ? 700 : l.weight, mono: l.mono || r.mono)
            if r.italic { font = NSFontManager.shared.convert(font, toHaveTrait: .italicFontMask) }
            var look: [NSAttributedString.Key: Any] = [
                .font: font, .foregroundColor: (r.ink ?? l.ink).color, .paragraphStyle: para,
            ]
            if let b = r.back { look[.backgroundColor] = b.color }
            if r.gone { look[.strikethroughStyle] = NSUnderlineStyle.single.rawValue }
            if let url = r.link {
                look[.toolTip] = url
                look[.link] = url
                look[.underlineStyle] = NSUnderlineStyle.single.rawValue
                look[.foregroundColor] = NSColor.linkColor
            }
            all.append(NSAttributedString(string: r.words, attributes: look))
        }
        return all
    }
}

func linkTarget(_ link: Any) -> String? { (link as? URL)?.absoluteString ?? link as? String }

final class WordsField: NSTextField, NSTextViewDelegate {
    var follow: ((String) -> Void)?

    /// A link in words that can be picked out: asked about by whoever wrote the words here, never just opened.
    func textView(_ textView: NSTextView, clickedOnLink link: Any, at charIndex: Int) -> Bool {
        if let to = linkTarget(link) { follow?(to) }
        return true
    }
    /// Words nobody can pick out leave the click to what they stand on.
    override func hitTest(_ at: NSPoint) -> NSView? { isSelectable ? super.hitTest(at) : nil }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { false }

    static func plain(_ words: String = "") -> WordsField {
        let f = WordsField(frame: .zero)
        f.isBezeled = false
        f.drawsBackground = false
        f.isEditable = false
        f.isSelectable = false
        f.stringValue = words
        return f
    }
}

final class Label: View {
    private let field: WordsField
    private var runs: [Run]?
    /// Says the whole of it on hover when it is cut.
    private var saysWhole = false
    private var atRight = false

    init(_ words: String) {
        field = .plain(words)
        super.init()
        ns.addSubview(field)
        dressOwn()
        breaks()
    }

    var text: String {
        get { field.stringValue }
        set {
            if runs == nil, text == newValue { return }
            runs = nil
            field.stringValue = newValue
            resize()
        }
    }
    /// Words of more than one look. Links are followed by `onLink`.
    func set(_ runs: [Run]) {
        self.runs = runs
        isSelectable = field.isSelectable
        dressOwn()
        resize()
    }
    /// Told where a link leads when it is clicked.
    func onLink(_ act: @escaping (String) -> Void) { field.follow = act }

    var wraps = false { didSet { breaks() } }
    /// Cut with an ellipsis when there is no room.
    var cuts = false { didSet { breaks() } }
    var lines = 0 { didSet { breaks() } }
    var isCentered = false {
        didSet {
            breaks()
            dressOwn()
        }
    }
    /// No wider than so many letters.
    var mostChars = 0 { didSet { resize() } }
    var isSelectable: Bool {
        get { field.isSelectable }
        set {
            field.isSelectable = newValue
            field.allowsEditingTextAttributes = newValue && runs != nil
        }
    }
    /// One line that is cut at its start, for the end of a path.
    func cutStart() {
        cuts = true
        field.lineBreakMode = .byTruncatingHead
    }
    /// For words that run from left to right, and still stand where the page's lines start.
    func atLineStart(_ on: Bool) {
        atRight = on && Mirror.isOn
        breaks()
    }
    /// Code is read from left to right in every language.
    func leftToRight() { field.baseWritingDirection = .leftToRight }

    // The same, one after another when a part is made.
    @discardableResult func oneLine() -> Self {
        wraps = false
        cuts = true
        saysWhole = true
        return self
    }
    @discardableResult func selectable() -> Self {
        isSelectable = true
        return self
    }
    @discardableResult func centered() -> Self {
        isCentered = true
        return self
    }
    @discardableResult func most(chars: Int) -> Self {
        mostChars = chars
        return self
    }

    override func dressOwn() {
        let l = lettering
        field.font = l.font
        field.textColor = l.ink.color
        if let runs { field.attributedStringValue = .rich(runs, l, centered: isCentered) }
    }
    private func breaks() {
        let one = !wraps
        field.usesSingleLineMode = one && cuts
        field.maximumNumberOfLines = one && cuts ? 1 : max(0, lines)
        field.lineBreakMode = one ? (cuts ? .byTruncatingTail : .byClipping) : .byWordWrapping
        field.cell?.wraps = !one
        field.cell?.truncatesLastVisibleLine = cuts
        field.alignment = isCentered ? .center : atRight ? .right : .natural
        resize()
    }

    private func needs(_ width: CGFloat) -> CGSize {
        let s = field.cell?.cellSize(forBounds: CGRect(0, 0, width, 1e5)) ?? .zero
        return CGSize(width: s.width.rounded(.up), height: s.height.rounded(.up))
    }
    override func measure() -> Wide {
        var liked = needs(1e5).width + 1
        if mostChars > 0 { liked = min(liked, CGFloat(mostChars) * (field.font?.pointSize ?? 13) * 0.56) }
        return Wide(wraps || cuts ? min(liked, 28) : liked, liked)
    }
    override func tall(at width: CGFloat) -> CGFloat {
        let whole = needs(wraps ? width : 1e5).height
        guard lines > 0 else { return whole }
        let line = field.font.map { ($0.ascender - $0.descender + $0.leading).rounded(.up) } ?? 16
        return min(whole, CGFloat(lines) * line + 2)
    }
    override func arrange(in at: CGRect) {
        if saysWhole { tip = needs(1e5).width > at.width + 1 ? field.stringValue : nil }
        // A field writes from its top, so what has more room than its words needs them moved to the middle.
        let words = min(tall(at: at.width), at.height)
        field.frame = CGRect(at.minX, at.minY + ((at.height - words) / 2).rounded(), at.width, words)
    }
}

// MARK: - Pictures

/// One of the system's symbols.
@MainActor func symbol(_ name: String, _ size: CGFloat, _ weight: Int = 400) -> NSImage? {
    guard let i = NSImage(systemSymbolName: name, accessibilityDescription: nil) else { return nil }
    return i.withSymbolConfiguration(.init(pointSize: size, weight: NSFont.weight(weight))) ?? i
}
final class Picture: View {
    private let view = NSImageView(frame: .zero)
    var name: String { didSet { if name != oldValue { dressOwn() } } }
    var pixels: CGFloat = 16 {
        didSet {
            dressOwn()
            resize()
        }
    }
    init(_ name: String) {
        self.name = name
        super.init()
        view.imageScaling = .scaleProportionallyDown
        ns.addSubview(view)
        dressOwn()
    }
    override func dressOwn() {
        view.image = symbol(name, pixels * 0.85)
        view.contentTintColor = lettering.ink.color
    }
    override func measure() -> Wide { Wide(pixels + 2, pixels + 2) }
    override func tall(at width: CGFloat) -> CGFloat { pixels + 2 }
    override func arrange(in at: CGRect) { view.frame = at }
}
