// Buttons, boxes to tick, and what listens to AppKit's controls.

import AppKit
import CoevonCore

/// Hears what is done with a control. A control does not keep its target, so the view does.
final class Ear: NSObject, NSSearchFieldDelegate, NSTextViewDelegate {
    var pressed: [() -> Void] = []
    var changed: [() -> Void] = []
    var left: [() -> Void] = []
    var entered: [() -> Void] = []
    /// What a key means while something is typed. True keeps the control from doing it.
    var order: ((Selector) -> Bool)?
    var follow: ((String) -> Void)?

    func listen(to control: NSControl) {
        control.target = self
        control.action = #selector(press(_:))
    }
    @objc func press(_ sender: Any?) { pressed.forEach { $0() } }

    func controlTextDidChange(_ n: Notification) { changed.forEach { $0() } }
    func controlTextDidBeginEditing(_ n: Notification) { entered.forEach { $0() } }
    func controlTextDidEndEditing(_ n: Notification) { left.forEach { $0() } }
    func control(_ control: NSControl, textView: NSTextView, doCommandBy what: Selector) -> Bool { order?(what) ?? false }

    func textDidChange(_ n: Notification) { changed.forEach { $0() } }
    func textDidEndEditing(_ n: Notification) { left.forEach { $0() } }
    func textView(_ textView: NSTextView, doCommandBy what: Selector) -> Bool { order?(what) ?? false }
    func textView(_ textView: NSTextView, clickedOnLink link: Any, at charIndex: Int) -> Bool {
        if let to = linkTarget(link) { follow?(to) }
        // Never opened without being asked about.
        return true
    }
}

@MainActor func spinning(_ size: CGFloat) -> NSProgressIndicator {
    let w = NSProgressIndicator(frame: CGRect(0, 0, size, size))
    w.style = .spinning
    w.controlSize = size > 20 ? .regular : .small
    w.isIndeterminate = true
    w.startAnimation(nil)
    return w
}

/// A button is AppKit's own while it shows words and a picture, and drawn here when it holds something else.
class Button: View {
    let control = NSButton(frame: .zero)
    fileprivate let ear = Ear()
    fileprivate(set) var icon = ""
    private(set) var words = ""
    private var clicked: [() -> Void] = []
    private var wheel: NSProgressIndicator?

    init() {
        super.init()
        control.title = ""
        control.bezelStyle = .push
        control.cell?.lineBreakMode = .byTruncatingTail
        ns.addSubview(control)
        ear.listen(to: control)
        ear.pressed.append { [weak self] in self?.click() }
        onClick { [weak self] _, _ in
            self?.pressedOnce()
            self?.clicked.forEach { $0() }
        }
        dressOwn()
    }
    convenience init(_ words: String, icon: String = "") {
        self.init()
        say(icon, words)
    }
    fileprivate func pressedOnce() {}

    func whenClicked(_ act: @escaping () -> Void) { clicked.append(act) }
    /// What it shows: a picture, words, or both.
    func say(_ icon: String, _ words: String) {
        (self.icon, self.words) = (icon, words)
        if !words.isEmpty {
            super.call(words)
            control.setAccessibilityLabel(words)
        }
        dressOwn()
        resize()
    }
    var label: String {
        get { words }
        set { say(icon, newValue) }
    }
    /// The name read out and said on hover, for a button that shows no words.
    override func call(_ words: String) {
        super.call(words)
        control.setAccessibilityLabel(words)
    }
    var child: View? {
        didSet {
            if oldValue !== child { oldValue?.leave() }
            if let child {
                add(child)
                setRole(role)
            }
            dressOwn()
            resize()
        }
    }
    fileprivate var role: NSAccessibility.Role { .button }
    /// What Return does in a dialog.
    func beDefault() { control.keyEquivalent = "\r" }

    /// Turns a small wheel in place of the picture while something is being done.
    var isBusy = false {
        didSet {
            guard isBusy != oldValue else { return }
            if isBusy {
                let w = spinning(14)
                ns.addSubview(w)
                wheel = w
                control.image = nil
            } else {
                wheel?.removeFromSuperview()
                wheel = nil
                dressOwn()
            }
            resize()
        }
    }

    override var ownControls: [NSControl] { child == nil ? [control] : [] }
    override func dressOwn() {
        control.isHidden = child != nil
        isFocusable = child != nil
        if child != nil { return }
        control.title = words
        let (flat, pill) = (has("flat"), has("pill-tag"))
        control.bezelStyle = pill ? .accessoryBar : flat ? .accessoryBarAction : .push
        control.showsBorderOnlyWhileMouseInside = flat
        control.bezelColor = has("suggested-action") ? .controlAccentColor : nil
        control.contentTintColor = style.ink?.color
        control.image = icon.isEmpty || isBusy ? nil : symbol(icon, 12, 500)
        control.imagePosition = icon.isEmpty ? .noImage : words.isEmpty ? .imageOnly : .imageLeading
        control.imageHugsTitle = true
    }
    override func measure() -> Wide {
        if let child { return child.widths }
        let w = control.intrinsicContentSize.width.rounded(.up)
        return Wide(words.isEmpty ? w : min(w, 44), w)
    }
    override func tall(at width: CGFloat) -> CGFloat {
        child?.height(at: width) ?? max(20, control.intrinsicContentSize.height.rounded(.up))
    }
    override func arrange(in at: CGRect) {
        if let child { return child.allocate(at) }
        control.frame = control.frame(forAlignmentRect: at)
        wheel?.frame = CGRect(at.minX + 6, at.minY + (at.height - 14) / 2, 14, 14)
    }
}
/// A button that stays on, alone or as one of several.
class Toggle: Button {
    private final class Group { var all: [Weakly<Toggle>] = [] }
    private var group: Group?
    private var toggled: [() -> Void] = []

    override init() {
        super.init()
        control.setButtonType(.pushOnPushOff)
    }
    var isOn = false {
        didSet {
            control.state = isOn ? .on : .off
            guard isOn != oldValue else { return }
            if isOn, let group {
                for o in group.all.compactMap(\.it) where o !== self { o.isOn = false }
            }
            showOn()
            toggled.forEach { $0() }
        }
    }
    fileprivate func showOn() { if child != nil { set("picked", isOn) } }
    func whenToggled(_ act: @escaping () -> Void) { toggled.append(act) }
    fileprivate override func pressedOnce() {
        // One of several stays on when it is pressed again. The control may already show it, and shows it again.
        isOn = !isOn || group != nil
    }
    func join(_ other: Toggle) {
        let g = other.group ?? group ?? Group()
        for t in [other, self] where !g.all.contains(where: { $0.it === t }) {
            g.all.append(Weakly(t))
            t.group = g
        }
    }
    override func dressOwn() {
        super.dressOwn()
        control.state = isOn ? .on : .off
    }
}
struct Weakly<T: AnyObject> {
    weak var it: T?
    init(_ it: T) { self.it = it }
}

/// A box to tick, or a round button when it is one of several. What is ticked may be a part of its own beside the box.
final class Check: Toggle {
    /// The room for the box, in front of what it holds.
    private static let tick: CGFloat = 22

    override init() {
        super.init()
        control.setButtonType(.switch)
    }
    override func join(_ other: Toggle) {
        super.join(other)
        for b in [self, other] {
            b.control.setButtonType(.radio)
            b.dressOwn()
        }
    }
    fileprivate override var role: NSAccessibility.Role { .checkBox }
    override var ownControls: [NSControl] { [control] }
    fileprivate override func showOn() { if child != nil { ns.setAccessibilityValue(isOn ? 1 : 0) } }
    override func dressOwn() {
        control.isHidden = false
        isFocusable = child != nil
        control.state = isOn ? .on : .off
        if child == nil {
            control.title = words
        } else {
            // One thing to the keyboard and to VoiceOver: the box together with what stands beside it.
            control.title = ""
            control.imagePosition = .imageOnly
            control.refusesFirstResponder = true
            control.setAccessibilityElement(false)
            ns.setAccessibilityValue(isOn ? 1 : 0)
        }
    }
    override func measure() -> Wide {
        guard let child else { return super.measure() }
        return Wide(child.widths.least + Self.tick, child.widths.liked + Self.tick)
    }
    override func tall(at width: CGFloat) -> CGFloat {
        guard let child else { return super.tall(at: width) }
        return max(18, child.height(at: width - Self.tick))
    }
    override func arrange(in at: CGRect) {
        guard let child else { return super.arrange(in: at) }
        // Beside the first line of what is to be ticked.
        let high = min(at.height, 18)
        control.frame = CGRect(at.minX, at.minY, 16, high).mirrored(in: at)
        let tall = child.height(at: at.width - Self.tick)
        let rest = CGRect(at.minX + Self.tick, at.minY + max(0, high - tall) / 2, at.width - Self.tick, max(tall, at.height - high))
        child.allocate(rest.mirrored(in: at))
    }
}
