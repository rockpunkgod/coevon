// What every part of the window is made of: an AppKit view, how it wants to be placed, and what it does when it is used.
//
// Places are worked out here rather than with constraints: a page is mostly words that wrap, so a height follows from a
// width, from the outside in.

import AppKit
import CoevonCore

enum Align { case fill, start, center, end }

/// The least width something can do with, and the one it would like.
struct Wide: Equatable {
    var least: CGFloat = 0
    var liked: CGFloat = 0
    init(_ least: CGFloat = 0, _ liked: CGFloat = 0) { (self.least, self.liked) = (least, liked) }
}

extension CGRect {
    init(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat) { self.init(x: x, y: y, width: max(0, w), height: max(0, h)) }
    init(_ b: Box) { self.init(CGFloat(b.x), CGFloat(b.y), CGFloat(b.w), CGFloat(b.h)) }
}

/// The keys held during a click or a key press. The command key is what adds to a selection on a Mac.
struct Mods: Equatable {
    var shift = false, command = false, option = false, control = false
    init() {}
    init(_ f: NSEvent.ModifierFlags) {
        (shift, command, option, control) = (f.contains(.shift), f.contains(.command), f.contains(.option), f.contains(.control))
    }
}

enum Key: Equatable {
    case enter, space, escape, tab, up, down, left, right, home, end, delete, other
    case char(Character)

    init(_ e: NSEvent) {
        guard let c = e.charactersIgnoringModifiers?.unicodeScalars.first else { self = .other; return }
        switch c.value {
        case 0x0D, 0x03: self = .enter
        case 0x20: self = .space
        case 0x1B: self = .escape
        case 0x09, 0x19: self = .tab
        case 0x7F, 0xF728: self = .delete
        case 0xF700: self = .up
        case 0xF701: self = .down
        case 0xF702: self = .left
        case 0xF703: self = .right
        case 0xF729: self = .home
        case 0xF72B: self = .end
        case 0xF704...0xF8FF: self = .other
        default: self = .char(Character(String(c).lowercased()))
        }
    }
}

/// A press that moves: whether it begins, goes on or ends.
enum Press { case down, move, up }

/// How far a wheel or two fingers went, where, and whether the distance is in points rather than lines.
struct Roll {
    var by: CGPoint
    var at: CGPoint
    var mods: Mods
    var fine: Bool
}

// MARK: - The part

/// A part of the window.
@MainActor class View {
    let ns: NSView
    private(set) weak var parent: View?
    private(set) var kids: [View] = []

    init(_ ns: NSView? = nil) {
        self.ns = ns ?? HostView()
        (self.ns as? HostView)?.owner = self
    }

    // What the kinds of parts answer for themselves. Sizes are of the content alone, without padding or margins.

    func measure() -> Wide { Wide() }
    /// How tall it is at that width.
    func tall(at width: CGFloat) -> CGFloat { 0 }
    /// Puts what is in it in its place.
    func arrange(in at: CGRect) {}
    /// Its own words take up the look around them.
    func dressOwn() {}
    func paintOwn(_ size: CGSize) { drawing?(size) }

    // MARK: Joining

    var shownKids: [View] { kids.filter(\.isVisible) }

    /// Puts a view in this one, inside `into` when the control keeps its content in a view of its own.
    func insert(_ kid: View, at place: Int = .max, into: NSView? = nil) {
        kid.leave()
        kid.parent = self
        let place = min(place, kids.count)
        let into = into ?? ns
        if place < kids.count {
            into.addSubview(kid.ns, positioned: .below, relativeTo: kids[place].ns)
        } else {
            into.addSubview(kid.ns)
        }
        kids.insert(kid, at: place)
        kid.dress()
        kid.spreadEnabled(isUsable)
        kid.resize()
    }
    func add(_ kid: View) { insert(kid) }
    /// Takes it out of what holds it.
    func leave() {
        guard let p = parent else { return }
        p.kids.removeAll { $0 === self }
        parent = nil
        ns.removeFromSuperview()
        given = nil
        p.resize()
    }
    func remove(_ kid: View) { if kid.parent === self { kid.leave() } }
    func clear() { kids.forEach { $0.leave() } }

    /// The nearest part of that kind around this one.
    func around<T: View>(_ kind: T.Type) -> T? {
        var up = parent
        while let v = up {
            if let t = v as? T { return t }
            up = v.parent
        }
        return nil
    }
    var inWindow: Bool { ns.window != nil }
    /// In a window and not behind another page.
    var isOnShow: Bool { inWindow && !ns.isHiddenOrHasHiddenAncestor }

    // MARK: How it is placed

    var isVisible = true {
        didSet {
            guard isVisible != oldValue else { return }
            ns.isHidden = !isVisible
            resize()
        }
    }
    var halign = Align.fill { didSet { resize() } }
    var valign = Align.fill { didSet { resize() } }
    var margins = Edges() { didSet { if margins != oldValue { resize() } } }
    /// The least size; zero leaves that side to the content.
    var least = CGSize.zero { didSet { resize() } }
    private var ownGrowth: (across: Bool?, down: Bool?)
    /// Wants what is left over, by its own word or because something in it does.
    var hexpand: Bool {
        get { ownGrowth.across ?? kids.contains { $0.isVisible && $0.hexpand } }
        set { ownGrowth.across = newValue; resize() }
    }
    var vexpand: Bool {
        get { ownGrowth.down ?? kids.contains { $0.isVisible && $0.vexpand } }
        set { ownGrowth.down = newValue; resize() }
    }
    /// The size it was last given.
    var size: CGSize { ns.frame.size }
    /// Where it is in another part it is somewhere inside of.
    func place(in outer: View) -> CGRect { ns.convert(ns.bounds, to: outer.ns) }

    private var width: Wide?
    private var heights: [(width: CGFloat, height: CGFloat)] = []
    private var given: CGRect?
    private var changed = true
    private var whenRootChanges: (() -> Void)?

    /// Something in it changed, so it and all around it are measured again.
    func resize() {
        var at: View? = self
        while let v = at {
            v.width = nil
            v.heights.removeAll()
            v.changed = true
            at = v.parent
            if at == nil { v.whenRootChanges?() }
        }
    }
    /// Makes this the outermost part of a window: it is as large as its AppKit view, and placed again when anything changes.
    func beRoot() {
        var due = false
        whenRootChanges = { [weak self] in
            if due { return }
            due = true
            later {
                due = false
                self?.settle()
            }
        }
        resize()
    }
    fileprivate func frameChanged() { whenRootChanges?() }
    /// Places everything in a root now.
    func settle() { fill(CGRect(origin: .zero, size: ns.bounds.size), moves: false) }

    /// The least and the liked width, with margins.
    var widths: Wide {
        if let width { return width }
        let own = measure()
        let min = max(own.least + style.pad.across, least.width, style.least.width)
        let liked = max(own.liked + style.pad.across, min)
        let w = Wide((min + margins.across).rounded(.up), (liked + margins.across).rounded(.up))
        width = w
        return w
    }
    /// How tall it is at a width, both with margins.
    func height(at width: CGFloat) -> CGFloat {
        if let h = heights.first(where: { $0.width == width }) { return h.height }
        var inner = width - margins.across
        if halign != .fill { inner = min(inner, widths.liked - margins.across) }
        let own = tall(at: max(0, inner - style.pad.across)) + style.pad.down
        let h = (max(own, least.height, style.least.height) + margins.down).rounded(.up)
        heights.append((width, h))
        return h
    }
    /// Gives it a place, in which it takes the part its alignment asks for.
    func allocate(_ a: CGRect) {
        var to = CGRect(x: a.minX + margins.left, y: a.minY + margins.top, width: 0, height: 0)
        var (w, h) = (a.width - margins.across, a.height - margins.down)
        if halign != .fill {
            let own = min(widths.liked - margins.across, w)
            to.origin.x += Self.shift(halign, w - own)
            w = own
        }
        if valign != .fill {
            let own = min(height(at: a.width) - margins.down, max(0, h))
            to.origin.y += Self.shift(valign, h - own)
            h = own
        }
        fill(CGRect(to.minX.rounded(), to.minY.rounded(), max(0, w).rounded(), max(0, h).rounded()), moves: true)
    }
    private static func shift(_ a: Align, _ spare: CGFloat) -> CGFloat {
        switch a {
        case .center: return spare / 2
        case .end: return spare
        default: return 0
        }
    }
    private func fill(_ to: CGRect, moves: Bool) {
        let before = given
        given = to
        let same = before?.size == to.size
        if moves, before != to { ns.frame = ns.frame(forAlignmentRect: to) }
        if same, !changed { return }
        changed = false
        if !same { ns.needsDisplay = true }
        let p = style.pad
        arrange(in: CGRect(p.left, p.top, to.width - p.across, to.height - p.down))
        if !same { whenPlaced.forEach { $0(to.size) } }
    }

    // MARK: How it looks

    private(set) var style = Style()
    private var classes: [String] = []

    func has(_ name: String) -> Bool { classes.contains(name) }
    func set(_ name: String, _ on: Bool) {
        guard has(name) != on else { return }
        if on { classes.append(name) } else { classes.removeAll { $0 == name } }
        style = Style(classes)
        ns.updateTrackingAreas()
        ns.needsDisplay = true
        dress()
        resize()
    }
    /// What it says is written in: its own look, or else the nearest one around it.
    var lettering: Lettering {
        var (ink, size, weight, mono) = (style.ink, style.size, style.weight, style.mono)
        var up = parent
        while let v = up {
            ink = ink ?? v.style.ink
            size = size ?? v.style.size
            weight = weight ?? v.style.weight
            mono = mono || v.style.mono
            up = v.parent
        }
        var l = Lettering()
        if let ink { l.ink = ink }
        if let size { l.size = size }
        if let weight { l.weight = weight }
        l.mono = mono
        return l
    }
    /// Words in it take up its look again.
    func dress() {
        dressOwn()
        kids.forEach { $0.dress() }
    }
    /// Everything in there takes up its look again, as when light turns to dark.
    static func dress(under v: NSView) {
        if let owner = (v as? HostView)?.owner { owner.dress() } else { v.subviews.forEach { dress(under: $0) } }
    }
    func redraw() { ns.needsDisplay = true }
    /// Draws on it what is given its size.
    var drawing: ((CGSize) -> Void)? { didSet { ns.clipsToBounds = true } }

    fileprivate var isHovered = false
    fileprivate var isPressed = false
    fileprivate func paint() {
        let r = ns.bounds
        if style.shadow {
            let s = NSShadow()
            s.shadowBlurRadius = 6
            s.shadowOffset = NSSize(width: 0, height: -1)
            s.shadowColor = .black.withAlphaComponent(0.25)
            NSGraphicsContext.saveGraphicsState()
            s.set()
            Tint(.window).color.setFill()
            NSBezierPath.rounded(r.insetBy(dx: 1, dy: 1), style.radius).fill()
            NSGraphicsContext.restoreGraphicsState()
        }
        if let f = style.fill {
            f.color.setFill()
            NSBezierPath.rounded(r, style.radius).fill()
        }
        if let h = style.hover, isUsable, isHovered || isPressed {
            Tint(h.hue, isPressed ? h.opacity * 1.8 : h.opacity).color.setFill()
            NSBezierPath.rounded(r, style.radius).fill()
        }
        if let line = style.line {
            line.tint.color.setStroke()
            let path = NSBezierPath.rounded(r.insetBy(dx: line.width / 2, dy: line.width / 2), style.radius - line.width / 2)
            path.lineWidth = line.width
            path.stroke()
        }
        paintOwn(r.size)
    }

    // MARK: How it is used

    /// Kept for as long as the view: what listens to its control.
    var kept: [AnyObject] = []
    var isSensitive = true {
        didSet { if isSensitive != oldValue { spreadEnabled(parent?.isUsable ?? true) } }
    }
    var isUsable: Bool { isSensitive && (parent?.isUsable ?? true) }
    /// Controls grey themselves; anything drawn here is dimmed.
    private func spreadEnabled(_ around: Bool) {
        let on = around && isSensitive
        for c in ownControls { c.isEnabled = on }
        if ownControls.isEmpty, !clicks.isEmpty { ns.alphaValue = on ? 1 : 0.45 }
        kids.forEach { $0.spreadEnabled(on) }
    }
    /// AppKit's controls that this part is made of.
    var ownControls: [NSControl] { [] }

    fileprivate var clicks: [(Mods, Int) -> Void] = []
    fileprivate var press: ((Press, CGPoint, Mods) -> Bool)?
    fileprivate var menu: ((CGPoint) -> Bool)?
    fileprivate var keys: ((Key, Mods) -> Bool)?
    fileprivate var focusing: [(Bool) -> Void] = []
    fileprivate var hovering: [(Bool) -> Void] = []
    fileprivate var moving: [(CGPoint) -> Void] = []
    fileprivate var scrolling: ((Roll) -> Bool)?
    fileprivate var zooming: ((CGFloat, CGPoint) -> Void)?
    fileprivate var whenGone: [() -> Void] = []
    fileprivate var whenShown: [() -> Void] = []
    fileprivate var dropped: (([String]) -> Bool)?
    private var whenPlaced: [(CGSize) -> Void] = []

    /// Whether it can be clicked at all; what is behind it gets the click otherwise.
    var isPickedOut = false { didSet { ns.setAccessibilitySelected(isPickedOut) } }
    var takesClicks = true
    var isFocusable = false

    /// Whether a click or a press does something.
    var isClickable: Bool { press != nil || !clicks.isEmpty }
    fileprivate var listens: Bool {
        press != nil || !clicks.isEmpty || menu != nil || scrolling != nil || dropped != nil || !hovering.isEmpty || !moving.isEmpty
            || ns.toolTip != nil || isFocusable || style.shadow
    }
    @discardableResult func focus() -> Bool { ns.window?.makeFirstResponder(ns) ?? false }
    /// The keyboard goes to it or to something in it. While a field is edited the keyboard goes to an editor that stands
    /// inside of it.
    var hasFocus: Bool {
        var v = ns.window?.firstResponder as? NSView
        while let at = v {
            if at === ns { return true }
            v = at.superview
        }
        return false
    }
    var tip: String? {
        get { ns.toolTip }
        set { ns.toolTip = newValue?.isEmpty == true ? nil : newValue }
    }
    /// What it is called when it is read out.
    private(set) var saidName = ""
    func call(_ words: String) {
        saidName = words
        ns.setAccessibilityLabel(words)
    }
    func setHelp(_ words: String) { ns.setAccessibilityHelp(words) }
    func setRole(_ role: NSAccessibility.Role) {
        ns.setAccessibilityElement(true)
        ns.setAccessibilityRole(role)
    }

    func onClick(_ act: @escaping (Mods, Int) -> Void) {
        clicks.append(act)
        spreadEnabled(parent?.isUsable ?? true)
    }
    func onTap(_ act: @escaping () -> Void) { onClick { _, _ in act() } }
    func click() { if isUsable { tellClick(Mods(), 1) } }
    fileprivate func tellClick(_ mods: Mods, _ count: Int) { clicks.forEach { $0(mods, count) } }
    /// Told where a press is while it is held. True when it is taken.
    func onPress(_ act: @escaping (Press, CGPoint, Mods) -> Bool) { press = act }
    /// A right click, or a click with the control key held.
    func onMenu(_ act: @escaping (CGPoint) -> Bool) { menu = act }
    func onKey(_ act: @escaping (Key, Mods) -> Bool) {
        keys = act
        isFocusable = true
    }
    func onFocus(_ act: @escaping (Bool) -> Void) { focusing.append(act) }
    func onHover(_ act: @escaping (Bool) -> Void) {
        hovering.append(act)
        ns.updateTrackingAreas()
    }
    func onMove(_ act: @escaping (CGPoint) -> Void) {
        moving.append(act)
        ns.updateTrackingAreas()
    }
    func onScroll(_ act: @escaping (Roll) -> Bool) { scrolling = act }
    func onZoom(_ act: @escaping (CGFloat, CGPoint) -> Void) { zooming = act }
    /// Taken out of its window.
    func onGone(_ act: @escaping () -> Void) { whenGone.append(act) }
    func onShown(_ act: @escaping () -> Void) { whenShown.append(act) }
    /// Told its size each time it gets another one.
    func onSize(_ act: @escaping (CGSize) -> Void) { whenPlaced.append(act) }
    func onDropFiles(_ act: @escaping ([String]) -> Bool) {
        dropped = act
        ns.registerForDraggedTypes([.fileURL])
    }
}

extension NSBezierPath {
    static func rounded(_ r: NSRect, _ radius: CGFloat) -> NSBezierPath {
        let k = max(0, min(radius, r.width / 2, r.height / 2))
        return NSBezierPath(roundedRect: r, xRadius: k, yRadius: k)
    }
}
extension NSPasteboard {
    /// The files put here by a drag or a copy.
    var files: [String] {
        (pasteboardItems ?? []).compactMap { $0.string(forType: .fileURL) }.compactMap { URL(string: $0)?.path }
    }
}

// MARK: - The AppKit side

final class HostView: NSView {
    fileprivate(set) weak var owner: View?

    override var isFlipped: Bool { true }
    override func draw(_ dirty: NSRect) { owner?.paint() }
    override func setFrameSize(_ size: NSSize) {
        let before = frame.size
        super.setFrameSize(size)
        if before != size { owner?.frameChanged() }
    }
    override func hitTest(_ at: NSPoint) -> NSView? {
        let found = super.hitTest(at)
        guard let v = owner else { return found }
        if !v.takesClicks || !v.isSensitive { return nil }
        // An empty part lets what is behind it have the click.
        return found === self && !v.listens ? nil : found
    }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { false }
    private func at(_ e: NSEvent) -> CGPoint { convert(e.locationInWindow, from: nil) }

    override func mouseDown(with e: NSEvent) {
        guard let v = owner else { return }
        let (p, mods) = (at(e), Mods(e.modifierFlags))
        if mods.control, v.menu?(p) == true { return }
        if v.isFocusable, v.press != nil { v.focus() }
        if v.press?(.down, p, mods) == true || !v.clicks.isEmpty {
            v.isPressed = true
            needsDisplay = true
        } else {
            super.mouseDown(with: e)
        }
    }
    override func mouseDragged(with e: NSEvent) { _ = owner?.press?(.move, at(e), Mods(e.modifierFlags)) }
    override func mouseUp(with e: NSEvent) {
        guard let v = owner else { return }
        guard v.isPressed else { return super.mouseUp(with: e) }
        v.isPressed = false
        needsDisplay = true
        let (p, mods) = (at(e), Mods(e.modifierFlags))
        _ = v.press?(.up, p, mods)
        if p.x >= 0, p.y >= 0, p.x <= bounds.width, p.y <= bounds.height { v.tellClick(mods, e.clickCount) }
    }
    override func rightMouseDown(with e: NSEvent) {
        if owner?.menu?(at(e)) != true { super.rightMouseDown(with: e) }
    }
    override func scrollWheel(with e: NSEvent) {
        let roll = Roll(
            by: CGPoint(x: e.scrollingDeltaX, y: e.scrollingDeltaY), at: at(e), mods: Mods(e.modifierFlags),
            fine: e.hasPreciseScrollingDeltas)
        if owner?.scrolling?(roll) != true { super.scrollWheel(with: e) }
    }
    override func magnify(with e: NSEvent) { owner?.zooming?(e.magnification, at(e)) }

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        trackingAreas.forEach(removeTrackingArea)
        guard let v = owner else { return }
        let moves = !v.moving.isEmpty
        guard v.style.hover != nil || !v.hovering.isEmpty || moves else { return }
        var what: NSTrackingArea.Options = [.mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect]
        if moves { what.insert(.mouseMoved) }
        addTrackingArea(NSTrackingArea(rect: bounds, options: what, owner: self, userInfo: nil))
    }
    private func hover(_ on: Bool) {
        guard let v = owner else { return }
        v.isHovered = on
        if v.style.hover != nil { needsDisplay = true }
        v.hovering.forEach { $0(on) }
    }
    override func mouseEntered(with e: NSEvent) { hover(true) }
    override func mouseExited(with e: NSEvent) { hover(false) }
    override func mouseMoved(with e: NSEvent) {
        let p = at(e)
        owner?.moving.forEach { $0(p) }
    }

    override var acceptsFirstResponder: Bool { owner.map { $0.isFocusable && $0.isSensitive } ?? false }
    override var canBecomeKeyView: Bool {
        guard let v = owner, v.isFocusable, v.isSensitive, !isHiddenOrHasHiddenAncestor else { return false }
        // Things that are only clicked are stepped through when the person has full keyboard access on, as in other programs.
        return v.keys != nil || NSApplication.shared.isFullKeyboardAccessEnabled
    }
    private func focused(_ on: Bool) -> Bool {
        noteFocusRingMaskChanged()
        owner?.focusing.forEach { $0(on) }
        return true
    }
    override func becomeFirstResponder() -> Bool { focused(true) }
    override func resignFirstResponder() -> Bool { focused(false) }
    override func keyDown(with e: NSEvent) {
        guard let v = owner else { return }
        let (k, mods) = (Key(e), Mods(e.modifierFlags))
        if v.keys?(k, mods) == true { return }
        if k == .space, !v.clicks.isEmpty { return v.tellClick(mods, 1) }
        super.keyDown(with: e)
    }
    override var focusRingMaskBounds: NSRect { bounds }
    override func drawFocusRingMask() { NSBezierPath.rounded(bounds, owner?.style.radius ?? 0).fill() }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        guard let v = owner else { return }
        if window == nil {
            v.isHovered = false
            v.whenGone.forEach { $0() }
        } else {
            v.whenShown.forEach { $0() }
        }
    }
    private static var wasDark: Bool?
    override func viewDidChangeEffectiveAppearance() {
        super.viewDidChangeEffectiveAppearance()
        needsDisplay = true
        if Self.wasDark != isDark {
            Self.wasDark = isDark
            later { App.shared?.looksChanged() }
        }
    }
    override func accessibilityPerformPress() -> Bool {
        guard let v = owner, v.isSensitive, !v.clicks.isEmpty else { return false }
        v.tellClick(Mods(), 1)
        return true
    }

    override func draggingEntered(_ sender: any NSDraggingInfo) -> NSDragOperation { owner?.dropped != nil ? .copy : [] }
    override func performDragOperation(_ sender: any NSDraggingInfo) -> Bool {
        let files = sender.draggingPasteboard.files
        return !files.isEmpty && owner?.dropped?(files) == true
    }
}
