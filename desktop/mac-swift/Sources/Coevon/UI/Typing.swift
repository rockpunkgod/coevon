// What is typed, lists to pick from, and the rest of AppKit's controls.

import AppKit
import CoevonCore

/// One line that is typed.
class Field: View {
    let control: NSTextField
    fileprivate let ear = Ear()
    /// The room it would like, in letters.
    var chars = 0 { didSet { resize() } }
    /// The most letters it takes.
    var mostLetters = 0
    /// A small button at its end, for a list to pick from.
    var more: Button? {
        didSet {
            oldValue?.leave()
            if let more { add(more) }
        }
    }

    fileprivate init(_ control: NSTextField) {
        self.control = control
        super.init()
        control.usesSingleLineMode = true
        control.cell?.isScrollable = true
        ns.addSubview(control)
        control.delegate = ear
        ear.changed.append { [weak self] in
            guard let self, self.mostLetters > 0, self.text.count > self.mostLetters else { return }
            self.control.stringValue = String(self.text.prefix(self.mostLetters))
        }
        hexpand = true
    }
    convenience init(_ value: String = "", placeholder: String = "") {
        self.init(NSTextField(frame: .zero))
        control.stringValue = value
        control.placeholderString = placeholder
    }
    var text: String {
        get { control.stringValue }
        set {
            guard text != newValue else { return }
            control.stringValue = newValue
            ear.changed.forEach { $0() }
        }
    }
    var trimmed: String { text.trimmingCharacters(in: .whitespacesAndNewlines) }
    override func call(_ words: String) {
        super.call(words)
        control.setAccessibilityLabel(words)
    }
    func onChange(_ act: @escaping () -> Void) { ear.changed.append(act) }
    /// Return was pressed.
    func onEnter(_ act: @escaping () -> Void) {
        onOrder { what in
            guard what == #selector(NSResponder.insertNewline(_:)) else { return false }
            act()
            return true
        }
    }
    func onLeave(_ act: @escaping () -> Void) { ear.left.append(act) }
    /// What a key means while something is typed here. True keeps the field from doing it.
    func onOrder(_ act: @escaping (Selector) -> Bool) {
        let before = ear.order
        ear.order = { act($0) || before?($0) == true }
    }
    @discardableResult override func focus() -> Bool { ns.window?.makeFirstResponder(control) ?? false }
    var isTyping: Bool { control.currentEditor() != nil }
    func selectAll() {
        focus()
        control.selectText(nil)
    }
    override var ownControls: [NSControl] { [control] }
    override func measure() -> Wide {
        let liked: CGFloat = chars > 0 ? CGFloat(chars) * 8 + 12 : 160
        return Wide(min(liked, 90), liked)
    }
    override func tall(at width: CGFloat) -> CGFloat { max(22, control.intrinsicContentSize.height) }
    override func arrange(in at: CGRect) {
        control.frame = CGRect(at.minX, at.minY, at.width - (more == nil ? 0 : 24), at.height).mirrored(in: at)
        more?.allocate(CGRect(at.maxX - 22, at.minY, 22, at.height).mirrored(in: at))
    }
}
final class SearchField: Field {
    private var late: Delay?
    init(placeholder: String = "") {
        super.init(NSSearchField(frame: .zero))
        control.placeholderString = placeholder
    }
    /// A moment after the last key, or at once when it is emptied.
    func onSearch(_ act: @escaping () -> Void) {
        let late = Delay(150, act)
        self.late = late
        onChange { [weak self] in
            if self?.text.isEmpty == true {
                late.stop()
                act()
            } else {
                late.restart()
            }
        }
    }
}

/// Several lines that are typed.
final class Writing: View {
    let control = NSTextView(frame: .zero)
    private let scroll = NSScrollView(frame: .zero)
    private let ghost = WordsField.plain()
    private let ear = Ear()
    private let leastTall, mostTall: CGFloat

    init(_ value: String = "", placeholder: String = "", least: CGFloat, most: CGFloat) {
        (leastTall, mostTall) = (least, max(least, most))
        super.init()
        control.isRichText = false
        control.allowsUndo = true
        control.drawsBackground = false
        control.font = .coevon(13)
        control.textColor = .labelColor
        control.textContainerInset = NSSize(width: 4, height: 7)
        control.isVerticallyResizable = true
        control.isHorizontallyResizable = false
        control.isAutomaticQuoteSubstitutionEnabled = false
        control.isAutomaticDashSubstitutionEnabled = false
        control.textContainer?.widthTracksTextView = true
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.documentView = control
        ghost.textColor = .placeholderTextColor
        ghost.font = .coevon(13)
        ns.addSubview(scroll)
        ns.addSubview(ghost)
        control.delegate = ear
        ear.changed.append { [weak self] in
            guard let self else { return }
            self.ghost.isHidden = !self.text.isEmpty
            self.resize()
        }
        hexpand = true
        self.placeholder = placeholder
        text = value
    }
    var text: String {
        get { control.string }
        set {
            guard text != newValue else { return }
            control.string = newValue
            ear.changed.forEach { $0() }
        }
    }
    var trimmed: String { text.trimmingCharacters(in: .whitespacesAndNewlines) }
    var placeholder = "" {
        didSet {
            ghost.stringValue = placeholder
            control.setAccessibilityPlaceholderValue(placeholder)
        }
    }
    override func call(_ words: String) {
        super.call(words)
        control.setAccessibilityLabel(words)
    }
    /// For code, which runs that way in every language.
    func leftToRight() { control.baseWritingDirection = .leftToRight }
    func monospace() { control.font = .coevon(12, mono: true) }
    var isEditable: Bool {
        get { control.isEditable }
        set { control.isEditable = newValue }
    }
    func onChange(_ act: @escaping () -> Void) { ear.changed.append(act) }
    func onLeave(_ act: @escaping () -> Void) { ear.left.append(act) }
    func onOrder(_ act: @escaping (Selector) -> Bool) { ear.order = act }
    var isTyping: Bool { control.window?.firstResponder === control }
    @discardableResult override func focus() -> Bool { ns.window?.makeFirstResponder(control) ?? false }

    private func needs(_ width: CGFloat) -> CGFloat {
        let side = control.textContainerInset
        // A last line that is empty has no words to measure.
        let words = text.isEmpty || text.hasSuffix("\n") ? text + " " : text
        let s = NSAttributedString(string: words, attributes: [.font: control.font ?? .coevon(13)])
        let room = NSSize(width: max(20, width - side.width * 2 - 12), height: 1e6)
        let r = s.boundingRect(with: room, options: [.usesLineFragmentOrigin, .usesFontLeading], context: nil)
        return r.height.rounded(.up) + side.height * 2 + 2
    }
    override func measure() -> Wide { Wide(80, 260) }
    override func tall(at width: CGFloat) -> CGFloat { min(max(needs(width), leastTall), mostTall) }
    override func arrange(in at: CGRect) {
        scroll.frame = at
        let room = scroll.contentSize
        control.minSize = room
        control.maxSize = NSSize(width: 1e7, height: 1e7)
        control.setFrameSize(NSSize(width: room.width, height: max(needs(room.width), room.height)))
        ghost.frame = CGRect(at.minX + 9, at.minY + 7, at.width - 18, at.height - 10)
    }
}

/// One of a list, picked from a menu.
final class DropDown: View {
    private let menu = NSPopUpButton(frame: .zero)
    private let ear = Ear()
    init(_ options: [String]) {
        super.init()
        // Added to the menu itself, since the button drops one of two titles that are the same.
        for o in options { menu.menu?.addItem(NSMenuItem(title: o, action: nil, keyEquivalent: "")) }
        ns.addSubview(menu)
        ear.listen(to: menu)
    }
    /// Its place in the list, or none.
    var selected: Int? {
        get { menu.indexOfSelectedItem < 0 ? nil : menu.indexOfSelectedItem }
        set {
            menu.selectItem(at: newValue ?? -1)
            resize()
        }
    }
    override func call(_ words: String) {
        super.call(words)
        menu.setAccessibilityLabel(words)
    }
    func onPick(_ act: @escaping () -> Void) { ear.pressed.append(act) }
    override var ownControls: [NSControl] { [menu] }
    override func measure() -> Wide {
        let w = menu.intrinsicContentSize.width.rounded(.up)
        return Wide(min(w, 70), w)
    }
    override func tall(at width: CGFloat) -> CGFloat { max(20, menu.intrinsicContentSize.height.rounded(.up)) }
    override func arrange(in at: CGRect) { menu.frame = menu.frame(forAlignmentRect: at) }
}

/// A number with two small arrows beside it.
final class NumberField: View {
    private let entry = Field()
    private let step = NSStepper(frame: .zero)
    private let ear = Ear()
    init(_ least: Double, _ most: Double, by: Double) {
        super.init()
        step.minValue = least
        step.maxValue = most
        step.increment = by
        step.valueWraps = false
        entry.chars = 5
        add(entry)
        ns.addSubview(step)
        ear.listen(to: step)
        ear.pressed.append { [weak self] in
            guard let self else { return }
            self.entry.text = String(Int(self.step.doubleValue))
        }
        entry.onChange { [weak self] in
            guard let self, let n = Double(self.entry.trimmed) else { return }
            self.step.doubleValue = n
        }
        value = Int(least)
    }
    var value: Int {
        get { Int(step.doubleValue.rounded()) }
        set { entry.text = String(newValue) }
    }
    override func call(_ words: String) {
        super.call(words)
        entry.call(words)
    }
    override var ownControls: [NSControl] { [step] }
    override func measure() -> Wide { Wide(entry.widths.least + 20, entry.widths.liked + 20) }
    override func tall(at width: CGFloat) -> CGFloat { 26 }
    override func arrange(in at: CGRect) {
        entry.allocate(CGRect(at.minX, at.minY + 2, at.width - 20, 22).mirrored(in: at))
        step.frame = CGRect(at.maxX - 17, at.minY - 1, 17, 28).mirrored(in: at)
    }
}

final class Spinner: View {
    private let wheel = spinning(16)
    init() {
        super.init()
        ns.addSubview(wheel)
        valign = .center
        halign = .start
    }
    override func measure() -> Wide { Wide(16, 16) }
    override func tall(at width: CGFloat) -> CGFloat { 16 }
    override func arrange(in at: CGRect) { wheel.frame = at }
}

/// Words beside one another, one of them picked.
final class Segments: View {
    let control = NSSegmentedControl(frame: .zero)
    private let ear = Ear()
    init(_ words: [String]) {
        super.init()
        control.trackingMode = .selectOne
        control.segmentCount = words.count
        for (i, w) in words.enumerated() { control.setLabel(w, forSegment: i) }
        ns.addSubview(control)
        ear.listen(to: control)
    }
    /// Changed here without telling anyone.
    var selected: Int {
        get { max(0, control.selectedSegment) }
        set { control.selectedSegment = newValue }
    }
    func onPick(_ act: @escaping (Int) -> Void) {
        ear.pressed.append { [weak self] in if let self { act(self.selected) } }
    }
    override func call(_ words: String) {
        super.call(words)
        control.setAccessibilityLabel(words)
    }
    override var ownControls: [NSControl] { [control] }
    override func measure() -> Wide {
        let w = control.intrinsicContentSize.width
        return Wide(min(w, 120), w)
    }
    override func tall(at width: CGFloat) -> CGFloat { control.intrinsicContentSize.height }
    override func arrange(in at: CGRect) { control.frame = at }
}

/// Lines of which one is picked, gone through with the arrow keys.
final class Rows: Stack {
    private var now: View?
    private var opened: [(View) -> Void] = []

    init(_ gap: CGFloat = 0) {
        super.init(down: true, gap)
        onKey { [weak self] k, m in
            guard let self, !m.command, !m.option, !m.control else { return false }
            let all = self.shownKids.filter { $0.has("line") }
            let at = all.firstIndex { $0 === self.selected }
            let to: Int
            switch (k, at) {
            case (.down, nil), (.home, _): to = 0
            case (.down, let i?): to = i + 1
            case (.up, let i?): to = i - 1
            case (.end, _): to = all.count - 1
            case (.enter, let i?), (.space, let i?):
                all[i].click()
                return true
            default: return false
            }
            if all.indices.contains(to) { self.open(all[to]) }
            return true
        }
        setRole(.list)
        // The line that is picked shows where the keyboard is, as in the system's own lists.
        ns.focusRingType = .none
    }
    /// Adds a line that can be picked.
    @discardableResult func line(_ kid: View) -> View {
        let row = Bin(kid)
        row.set("line", true)
        row.onTap { [weak self, weak row] in
            guard let self, let row else { return }
            self.focus()
            self.open(row)
        }
        add(row)
        return row
    }
    private func open(_ row: View) {
        select(row)
        opened.forEach { $0(row) }
    }
    var selected: View? { now?.parent == nil ? nil : now }
    /// Shows it as picked without opening it.
    func select(_ row: View?) {
        if now !== row { now?.set("now", false) }
        now = row
        row?.set("now", true)
    }
    func onOpen(_ act: @escaping (View) -> Void) { opened.append(act) }
}
