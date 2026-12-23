// What scrolls and what opens.

import AppKit

private final class Paper: NSView {
    override var isFlipped: Bool { true }
}
private final class ScrollView: NSScrollView {
    var onlyAcross = false
    /// One that only moves sideways leaves the rest of the wheel to the page it stands on.
    override func scrollWheel(with e: NSEvent) {
        if onlyAcross, abs(e.scrollingDeltaY) >= abs(e.scrollingDeltaX) {
            nextResponder?.scrollWheel(with: e)
        } else {
            super.scrollWheel(with: e)
        }
    }
}

final class Scroller: View {
    private let view = ScrollView(frame: .zero)
    private let paper = Paper(frame: .zero)
    private let across, down: Bool
    /// As tall as its content, up to the most.
    var isNatural = false { didSet { resize() } }
    var mostTall: CGFloat = 0 { didSet { resize() } }
    private var moved: Ear?

    init(across: Bool = false, down: Bool = true) {
        (self.across, self.down) = (across, down)
        super.init()
        view.onlyAcross = !down
        view.drawsBackground = false
        view.hasVerticalScroller = down
        view.hasHorizontalScroller = across
        view.autohidesScrollers = true
        view.scrollerStyle = .overlay
        view.documentView = paper
        ns.addSubview(view)
    }
    var child: View? {
        get { kids.first }
        set {
            clear()
            if let newValue { insert(newValue, into: paper) }
        }
    }
    /// How far down it is, how tall a view of it is, and how tall all of it is.
    var position: (top: CGFloat, page: CGFloat, all: CGFloat) {
        let clip = view.contentView.bounds
        return (clip.minY, clip.height, paper.frame.height)
    }
    var left: CGFloat { view.contentView.bounds.minX }
    func go(to y: CGFloat) {
        let (_, page, all) = position
        scroll(CGPoint(x: left, y: min(max(0, y), max(0, all - page))))
    }
    func goToEnd() { go(to: .greatestFiniteMagnitude) }
    func goToStart() { scroll(.zero) }
    private func scroll(_ to: CGPoint) {
        view.contentView.scroll(to: to)
        view.reflectScrolledClipView(view.contentView)
    }
    /// Its content can be made larger and smaller, with two fingers as well.
    func zooms(_ least: CGFloat, _ most: CGFloat) {
        view.allowsMagnification = true
        view.minMagnification = least
        view.maxMagnification = most
    }
    var zoom: CGFloat {
        get { view.magnification }
        set { view.magnification = newValue }
    }
    /// Told whenever it moves, by hand or not.
    func onScrolled(_ act: @escaping () -> Void) {
        if moved == nil {
            let ear = Ear()
            view.contentView.postsBoundsChangedNotifications = true
            NotificationCenter.default.addObserver(
                ear, selector: #selector(Ear.press(_:)), name: NSView.boundsDidChangeNotification, object: view.contentView)
            moved = ear
        }
        moved?.pressed.append(act)
    }

    override func measure() -> Wide {
        let w = child?.widths ?? Wide()
        return across ? Wide(min(w.least, 40), w.liked) : w
    }
    override func tall(at width: CGFloat) -> CGFloat {
        guard isNatural, let child else { return 0 }
        let w = child.widths
        let h = child.height(at: across ? max(width, w.least > width ? w.least : w.liked) : width)
        return mostTall > 0 ? min(h, mostTall) : h
    }
    override func arrange(in at: CGRect) {
        view.frame = at
        guard let child else { return }
        let room = view.contentSize
        let w = across ? max(room.width, child.widths.liked) : room.width
        let h = max(child.height(at: w), room.height)
        paper.setFrameSize(NSSize(width: w, height: h))
        child.allocate(CGRect(0, 0, w, h))
    }
}

/// A line that opens what is under it.
final class Expander: View {
    private static let room: CGFloat = 16
    private let arrow = NSButton(frame: .zero)
    private let ear = Ear()
    private var told: [() -> Void] = []

    init(_ words: String) {
        super.init()
        arrow.bezelStyle = .disclosure
        arrow.setButtonType(.pushOnPushOff)
        arrow.title = ""
        arrow.setAccessibilityLabel(words)
        ns.addSubview(arrow)
        ear.listen(to: arrow)
        ear.pressed.append { [weak self] in self?.isOpen.toggle() }
        let l = Label(words)
        l.wraps = true
        head = l
        wearHead(nil)
        call(words)
    }
    var label: String {
        get { saidName }
        set {
            (head as? Label)?.text = newValue
            call(newValue)
        }
    }
    /// The whole line opens it, not only the arrow.
    private var line: Bin?
    var head: View? { didSet { wearHead(oldValue) } }
    private func wearHead(_ old: View?) {
        line?.leave()
        let l = Bin(head)
        l.onTap { [weak self] in self?.isOpen.toggle() }
        line = l
        add(l)
    }
    var child: View? {
        didSet {
            oldValue?.leave()
            if let child {
                child.isVisible = isOpen
                add(child)
            }
            resize()
        }
    }
    var isOpen = false {
        didSet {
            arrow.state = isOpen ? .on : .off
            guard isOpen != oldValue else { return }
            told.forEach { $0() }
            child?.isVisible = isOpen
            resize()
        }
    }
    func onOpen(_ act: @escaping () -> Void) { told.append(act) }

    private var inner: View? { isOpen ? child : nil }
    override func measure() -> Wide {
        let (h, c) = (line?.widths ?? Wide(), inner?.widths ?? Wide())
        return Wide(max(h.least + Self.room, c.least), max(h.liked + Self.room, c.liked))
    }
    override func tall(at width: CGFloat) -> CGFloat {
        max(16, line?.height(at: width - Self.room) ?? 0) + (inner?.height(at: width) ?? 0)
    }
    override func arrange(in at: CGRect) {
        let h = max(16, line?.height(at: at.width - Self.room) ?? 0)
        arrow.frame = CGRect(at.minX - 2, at.minY + (min(h, 18) - 14) / 2, 14, 14).mirrored(in: at)
        line?.allocate(CGRect(at.minX + Self.room, at.minY, at.width - Self.room, h).mirrored(in: at))
        inner?.allocate(CGRect(at.minX, at.minY + h, at.width, at.height - h))
    }
}
