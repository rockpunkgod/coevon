// What opens over the window: sheets, questions, popovers and lists of hints.

import AppKit
import CoevonCore

/// The view that fills a window or a popover, told to place what is in it.
@MainActor func surface(_ child: View) -> View {
    let root = Overlay()
    root.add(child)
    root.beRoot()
    return root
}

// MARK: - Sheets

private final class SheetWindow: NSPanel {
    weak var owner: Dialog?
    override var canBecomeKey: Bool { true }
    /// Escape, and the command key with a full stop.
    override func cancelOperation(_ sender: Any?) { owner?.close() }
}

/// A panel that hangs from the window until it is done with.
@MainActor class Dialog {
    private let window: SheetWindow
    private let root: View
    private let body: Stack
    private let titleLabel = Kit.title("").oneLine().margin(16, 20, 10).visible(false)
    private var isOpen = false
    private var closed: [() -> Void] = []
    private var refused: [() -> Void] = []
    var width: CGFloat = 480
    /// A height of its own; without one it is as tall as its content.
    var height: CGFloat = 0
    var canClose = true

    private static var open: [Dialog] = []
    /// The panel opened last.
    static var current: Dialog? { open.last }
    /// The window, or the sheet that hangs lowest from it.
    static var topWindow: NSWindow {
        var w: NSWindow = app.window
        while let s = w.attachedSheet { w = s }
        return w
    }

    init() {
        body = col(0, titleLabel)
        root = surface(body)
        window = SheetWindow(
            contentRect: CGRect(0, 0, 480, 320), styleMask: [.titled, .resizable, .fullSizeContentView], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = root.ns
        window.autorecalculatesKeyViewLoop = true
        window.owner = self
        // As tall as what is in it, also when that changes.
        body.onSize { [weak self] _ in later { if self?.isOpen == true { self?.fit() } } }
    }
    var title: String {
        get { titleLabel.text }
        set {
            titleLabel.text = newValue
            titleLabel.isVisible = !newValue.isEmpty
            window.title = newValue
        }
    }
    func setChild(_ kid: View) {
        body.kids.dropFirst().forEach { $0.leave() }
        body.add(kid.growDown())
    }
    func onClosed(_ act: @escaping () -> Void) { closed.append(act) }
    /// Asked to close while it may not.
    func onRefused(_ act: @escaping () -> Void) { refused.append(act) }

    private var wanted: CGSize {
        let room = app.window.frame.size
        let w = max(280, min(width, room.width - 40))
        return CGSize(width: w, height: min(height > 0 ? height : body.height(at: w), max(240, room.height - 90)))
    }
    private func fit() {
        let now = root.size
        let tall = wanted.height
        if height > 0 || abs(tall - now.height) < 1 { return }
        // The upper edge stays where it hangs.
        var r = window.frame
        let new = window.frameRect(forContentRect: CGRect(0, 0, now.width, tall)).size
        r.origin.y += r.height - new.height
        r.size = new
        window.setFrame(r, display: true)
    }
    func present() {
        guard !isOpen else { return }
        isOpen = true
        window.setContentSize(wanted)
        root.settle()
        Self.topWindow.beginSheet(window)
        // Kept until it is closed.
        Self.open.append(self)
    }
    /// Closes when it may, and says so.
    @discardableResult func close() -> Bool {
        guard canClose else {
            refused.forEach { $0() }
            return false
        }
        forceClose()
        return true
    }
    func forceClose() {
        guard isOpen else { return }
        isOpen = false
        if let p = window.sheetParent { p.endSheet(window) } else { window.orderOut(nil) }
        Self.open.removeAll { $0 === self }
        let all = closed
        closed = []
        all.forEach { $0() }
    }
}

/// A sheet with a title, content that scrolls, and buttons below it. The first one closes it.
final class Panel: Dialog {
    let content = col(12).margin(4, 20, 16)
    let buttons = Flow().margin(10, 20, 16).align(.end)
    private var done: Button?

    init(_ title: String, width: CGFloat) {
        super.init()
        let done = Kit.secondary("", tr("library-close")) { [weak self] in self?.close() }
        self.done = done
        buttons.add(done)
        let s = Scroller()
        s.child = content
        s.isNatural = true
        self.title = title
        self.width = width
        setChild(col(0, s.growDown(), Separator(), buttons))
    }
    /// Its way out is called Cancel, where something is filled in.
    func cancels() { done?.label = tr("group-cancel") }
}

// MARK: - Questions

/// A question, with fields of its own when it has any; its answers can be used only when the fields allow it.
@MainActor final class Question {
    private struct Answer {
        var id, words: String
        var main: Bool
    }
    private static let width: CGFloat = 420
    private static var open = 0
    private let alert = NSAlert()
    private var answers: [Answer] = []
    private var off: Set<String> = []
    private let fields: View?
    private var root: View?
    private var isCareful = false

    init(_ title: String, _ text: String, fields: View? = nil) {
        self.fields = fields
        alert.messageText = title
        alert.informativeText = text
    }
    static var isOpen: Bool { open > 0 }

    @discardableResult func answer(_ id: String, _ words: String, main: Bool = false) -> Self {
        answers.append(Answer(id: id, words: words, main: main))
        return self
    }
    /// Return does nothing until the person has looked: the main answer is only clicked.
    @discardableResult func careful() -> Self {
        isCareful = true
        return self
    }
    func enable(_ id: String, _ on: Bool) {
        if on { off.remove(id) } else { off.insert(id) }
        for (b, a) in zip(alert.buttons, order) where a.id == id { b.isEnabled = on }
    }
    /// The main answer comes first, which is where a Mac puts it.
    private var order: [Answer] {
        answers.filter(\.main) + answers.filter { !$0.main } + [Answer(id: "no", words: tr("group-cancel"), main: false)]
    }
    /// The answer picked, or "no".
    func ask() async -> String {
        let order = order
        for a in order {
            let b = alert.addButton(withTitle: a.words)
            b.isEnabled = !off.contains(a.id)
            b.keyEquivalent = a.id == "no" ? "\u{1b}" : a.main && !isCareful ? "\r" : ""
        }
        if let fields {
            let root = surface(fields)
            self.root = root
            place()
            fields.onSize { [weak self] _ in later { self?.place() } }
            alert.accessoryView = root.ns
        }
        Self.open += 1
        let r: NSApplication.ModalResponse = await withCheckedContinuation { done in
            alert.beginSheetModal(for: Dialog.topWindow) { done.resume(returning: $0) }
            if let root { Self.focusFirst(root) }
        }
        Self.open -= 1
        root = nil
        let at = r.rawValue - NSApplication.ModalResponse.alertFirstButtonReturn.rawValue
        return order.indices.contains(at) ? order[at].id : "no"
    }
    private func place() {
        guard let root, let fields else { return }
        let h = min(fields.height(at: Self.width), 460)
        guard abs(root.size.height - h) >= 1 else { return }
        root.ns.frame = CGRect(0, 0, Self.width, h)
        root.settle()
        alert.layout()
    }
    /// The keyboard goes to the first thing that is typed in.
    @discardableResult static func focusFirst(_ v: View) -> Bool {
        v.kids.contains { k in
            if k is Field || k is Writing { return k.focus() || true }
            return focusFirst(k)
        }
    }
}

// MARK: - Popovers

/// Something shown beside a part of the window until the person looks elsewhere.
@MainActor final class Popover: NSObject, NSPopoverDelegate {
    private let own = NSPopover()
    private var root: View?
    private var closed: [() -> Void] = []
    private var me: Popover?
    /// Its width; without one it is as wide as its content likes.
    var width: CGFloat = 0
    var mostTall: CGFloat = 560

    override init() {
        super.init()
        own.behavior = .transient
        own.animates = Kit.motion
        own.delegate = self
    }
    /// Stays while the person does something else, until it is closed.
    func stays() { own.behavior = .applicationDefined }

    private(set) weak var child: View?
    func setChild(_ kid: View) {
        child = kid
        let s = Scroller().margin(12, 12, 12)
        s.child = kid
        s.isNatural = true
        let root = surface(s)
        let c = NSViewController()
        c.view = root.ns
        own.contentViewController = c
        self.root = root
        kid.onSize { [weak self] _ in later { self?.fit() } }
        fit()
    }
    private func fit() {
        guard let s = root?.kids.first else { return }
        let w = width > 0 ? width : min(max(s.widths.liked, 120), 460)
        let size = CGSize(width: w, height: min(s.height(at: w), mostTall))
        if own.contentSize != size { own.contentSize = size }
    }
    func popup(_ beside: View) { popup(on: beside.ns, beside.ns.bounds) }
    /// At a place in a part of the window rather than beside the whole of it.
    func popup(in part: View, at: CGPoint) { popup(on: part.ns, CGRect(at.x, at.y, 1, 1)) }
    func popup(on view: NSView, _ place: CGRect, edge: NSRectEdge = .maxY) {
        guard view.window != nil else { return }
        own.show(relativeTo: place, of: view, preferredEdge: edge)
        // Kept while it is shown.
        me = self
    }
    func popdown() { if isShown { own.close() } }
    var isShown: Bool { own.isShown }
    func onClosed(_ act: @escaping () -> Void) { closed.append(act) }
    func popoverDidClose(_ notification: Notification) {
        closed.forEach { $0() }
        me = nil
    }
}

// MARK: - What a search may mean

/// A short list under a field that never takes the keyboard from it.
@MainActor final class Hints {
    private let panel = NSPanel(
        contentRect: CGRect(0, 0, 320, 100), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: true)
    private let body = col(0).margin(6, 6, 6)
    private let root: View

    init() {
        root = surface(body)
        panel.isReleasedWhenClosed = false
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = true
        let back = NSVisualEffectView(frame: .zero)
        back.material = .menu
        back.state = .active
        back.wantsLayer = true
        back.layer?.cornerRadius = 10
        back.layer?.masksToBounds = true
        root.ns.autoresizingMask = [.width, .height]
        root.ns.frame = back.bounds
        back.addSubview(root.ns)
        panel.contentView = back
    }
    func show(under view: NSView, _ lines: [View], least: CGFloat) {
        guard let w = view.window else { return }
        body.clear()
        lines.forEach(body.add)
        let r = w.convertToScreen(view.convert(view.bounds, to: nil))
        let width = max(r.width, least)
        let height = min(root.height(at: width), 420)
        panel.setFrame(CGRect(r.maxX - width, r.minY - height - 4, width, height), display: true)
        root.settle()
        if !isShown { w.addChildWindow(panel, ordered: .above) }
    }
    func hide() {
        panel.parent?.removeChildWindow(panel)
        panel.orderOut(nil)
    }
    var isShown: Bool { panel.parent != nil }
}
extension View {
    /// The keyboard goes to the first thing in here that is typed in.
    @discardableResult func focusFirst() -> Bool { Question.focusFirst(self) }
}
