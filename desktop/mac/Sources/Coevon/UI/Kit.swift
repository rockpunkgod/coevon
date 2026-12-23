// The few pieces every page is made of, so spacing, tone and behaviour stay the same everywhere.

import AppKit
import CoevonCore

/// Anything that can stand in a row or a column. Nothing, and an empty list, add nothing.
@MainActor protocol Kid { var parts: [View] { get } }
extension View: Kid { var parts: [View] { [self] } }
extension Array: Kid where Element: Kid { var parts: [View] { flatMap(\.parts) } }
extension Optional: Kid where Wrapped: Kid { var parts: [View] { self?.parts ?? [] } }

/// Parts under one another.
@MainActor func col(_ gap: CGFloat, _ kids: (any Kid)?...) -> Stack {
    let b = Stack(down: true, gap)
    kids.forEach { $0?.parts.forEach(b.add) }
    return b
}
/// Parts beside one another.
@MainActor func row(_ gap: CGFloat, _ kids: (any Kid)?...) -> Stack {
    let b = Stack(down: false, gap)
    kids.forEach { $0?.parts.forEach(b.add) }
    return b
}
/// Parts beside one another, onto the next line when there is no room.
@MainActor func wrap(_ kids: (any Kid)?...) -> Flow {
    let b = Flow()
    kids.forEach { $0?.parts.forEach(b.add) }
    return b
}

// What is said of a part when it is made, one after another.
extension View {
    @discardableResult func wear(_ names: String...) -> Self {
        for n in names where !n.isEmpty { set(n, true) }
        return self
    }
    @discardableResult func align(_ h: Align? = nil, _ v: Align? = nil) -> Self {
        if let h { halign = h }
        if let v { valign = v }
        return self
    }
    @discardableResult func grow(_ on: Bool = true) -> Self {
        hexpand = on
        return self
    }
    @discardableResult func growDown(_ on: Bool = true) -> Self {
        vexpand = on
        return self
    }
    @discardableResult func margin(_ top: CGFloat, _ side: CGFloat, _ bottom: CGFloat) -> Self {
        margins = Edges(top: top, right: side, bottom: bottom, left: side)
        return self
    }
    @discardableResult func tipped(_ words: String?) -> Self {
        tip = words
        return self
    }
    /// The name read out for something that shows no words, also said on hover.
    @discardableResult func named(_ words: String) -> Self {
        call(words)
        tip = words
        return self
    }
    @discardableResult func called(_ words: String) -> Self {
        call(words)
        return self
    }
    @discardableResult func visible(_ on: Bool) -> Self {
        isVisible = on
        return self
    }
    @discardableResult func sensitive(_ on: Bool) -> Self {
        isSensitive = on
        return self
    }

    /// Keeps what a part is filled by for as long as the part is on show. Being moved within the window is not being gone.
    @discardableResult func hold(_ what: AnyObject) -> Self {
        var kept: AnyObject? = what
        onGone { [weak self] in
            later { if self?.inWindow != true { kept = nil } }
        }
        _ = kept
        return self
    }
    /// Calls `act` every second for as long as the part is in a window.
    func everySecond(_ act: @escaping () -> Void) {
        every(1000) { [weak self] in
            guard let self, self.inWindow else { return false }
            act()
            return true
        }
    }
    /// Scrolls so that the part is in view, once it has its place.
    func intoView() {
        after(60) { [self] in
            guard inWindow, let s = around(Scroller.self), let content = s.child else { return }
            let (at, p) = (place(in: content), s.position)
            if at.minY < p.top || at.maxY > p.top + p.page { s.go(to: at.minY - 24) }
        }
    }
    /// Turned on for a moment, so a change is seen.
    func light() {
        guard Kit.motion else { return }
        set("lit", true)
        after(600) { [weak self] in self?.set("lit", false) }
    }
    fileprivate func shake(_ n: Int = 0) {
        let steps: [CGFloat] = [-4, 8, -8, 8, -4]
        guard steps.indices.contains(n) else { return }
        ns.frame.origin.x += steps[n]
        after(50) { [weak self] in self?.shake(n + 1) }
    }
}

@MainActor enum Kit {
    static var motion: Bool {
        switch App.motionChoice {
        case "on": return true
        case "reduced": return false
        default: return !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        }
    }

    // MARK: Words

    static func text(_ words: String, _ classes: String...) -> Label {
        let l = Label(words)
        l.wraps = true
        classes.forEach { l.set($0, true) }
        return l
    }
    static func hint(_ words: String) -> Label { text(words, "dim-label", "small") }
    static func strong(_ words: String) -> Label { text(words, "heading") }
    static func title(_ words: String) -> Label { text(words, "title-4") }
    static func toneClass(_ tone: String) -> String {
        ["accent": "accent", "success": "success", "warn": "warning", "danger": "error"][tone] ?? "dim-label"
    }
    static func tone(_ tone: String, _ words: String) -> Label { text(words, toneClass(tone), "small") }
    static func mono(_ words: String) -> Label {
        let l = text(words, "monospace", "small").selectable()
        l.leftToRight()
        l.atLineStart(true)
        return l
    }
    /// Code as it is written: no wrapping unless asked, always left to right, and it can be copied.
    static func code(_ words: String, wraps: Bool = false) -> Label {
        let l = mono(words)
        l.atLineStart(false)
        l.wraps = wraps
        return l
    }
    static func icon(_ name: String, _ size: CGFloat = 16) -> Picture {
        let i = Picture(name)
        if size != 16 { i.pixels = size }
        return i
    }
    static func quietIcon(_ name: String, _ size: CGFloat) -> Picture { icon(name, size).wear("dim-label") }

    static func pill(_ tone: String, _ words: String, tip: String? = nil) -> Label {
        let l = Label(words).wear("tag", "tag-" + (["accent", "success", "warn", "danger"].contains(tone) ? tone : "neutral"))
        l.cuts = true
        return l.align(.start, .center).tipped(tip)
    }
    /// A state that may be a sentence: two lines at most, the rest on hover.
    static func statusPill(_ tone: String, _ words: String) -> Label {
        let l = pill(tone, words)
        l.wraps = true
        l.lines = 2
        return l
    }
    /// A role, with the picture that stands for its kind of work.
    static func role(_ label: String, _ tip: String) -> Stack {
        row(4, quietIcon(roleIcon(label), 12), Label(label)).wear("tag", "tag-neutral").align(.start, .center).tipped(tip)
    }
    static func roleIcon(_ label: String) -> String {
        let low = label.lowercased()
        func has(_ id: String) -> Bool { low.contains(tr(id).lowercased()) }
        func isNamed(_ id: String) -> Bool { low == tr(id).lowercased() }
        if label.contains("后端") || has("role-word-backend") { return "server.rack" }
        if label.contains("前端") || label.contains("设计") || isNamed("role-name-frontend") || isNamed("role-name-design")
            || has("role-word-design") {
            return "paintbrush"
        }
        if label.contains("用户") || label == tr("tasks-you") || has("role-word-user") { return "person.crop.circle" }
        return "person.2"
    }

    // MARK: Buttons

    enum Look: String { case primary = "suggested-action", secondary = "", ghost = "flat" }
    static func button(_ look: Look, _ icon: String, _ words: String, _ act: @escaping () -> Void = {}) -> Button {
        let b = Button().wear(look.rawValue)
        b.say(icon, words)
        b.whenClicked(act)
        return b.align(.start, .center)
    }
    /// Shows that it is working until the work is done; the work says whether it went well.
    static func slow(_ look: Look, _ icon: String, _ words: String, _ act: @escaping @MainActor () async -> Bool) -> Button {
        let b = button(look, icon, words)
        b.whenClicked { [weak b] in if let b { go { await working(b, act) } } }
        return b
    }
    static func primary(_ icon: String, _ words: String, _ act: @escaping () -> Void = {}) -> Button { button(.primary, icon, words, act) }
    static func secondary(_ icon: String, _ words: String, _ act: @escaping () -> Void = {}) -> Button { button(.secondary, icon, words, act) }
    static func ghost(_ icon: String, _ words: String, _ act: @escaping () -> Void = {}) -> Button { button(.ghost, icon, words, act) }
    static func iconButton(_ icon: String, _ words: String, _ act: @escaping () -> Void = {}) -> Button {
        button(.ghost, icon, "", act).named(words)
    }
    /// Words that lead somewhere.
    static func link(_ words: String, _ act: @escaping () -> Void = {}) -> Button {
        let b = Button().wear("flat", "quiet-link").align(.start, .center)
        b.child = text(words)
        b.call(words)
        b.whenClicked(act)
        return b
    }
    /// Turns the button's wheel until the work is done, and shakes it when the work went wrong.
    static func working(_ b: Button, _ work: () async -> Bool) async {
        if b.has("working") { return }
        b.set("working", true)
        // Quick work never flickers.
        let slow = Delay(150) { [weak b] in b?.isBusy = true }
        slow.restart()
        let ok = await work()
        slow.stop()
        b.set("working", false)
        b.isBusy = false
        if !ok, motion { b.shake() }
    }
    /// A button that cannot be used yet, and why, said beside it rather than only on hover.
    static func blocked(_ b: Button, _ reason: String?) -> View {
        b.isSensitive = reason == nil
        guard let reason else { return b }
        b.setHelp(reason)
        return row(8, b, hint(reason).most(chars: 50).align(nil, .center))
    }
    /// A question whose answer opens beside it.
    static func explain(_ question: String, _ answer: String) -> Button {
        let b = link(question)
        b.whenClicked { [weak b] in if let b { popover(b, text(answer).selectable().most(chars: 44)) } }
        return b
    }
    /// Something shown beside a part until the person looks elsewhere.
    @discardableResult static func popover(_ beside: View, _ content: View) -> Popover {
        let p = Popover()
        p.setChild(content)
        p.popup(beside)
        return p
    }

    // MARK: Containers

    static func card(_ child: View) -> Stack { col(0, child).wear("card", "padded") }
    static func inset(_ child: View) -> Stack { col(0, child).wear("inset") }
    /// One thing that fills the row, and one at its end.
    static func split(_ main: View, _ side: View) -> Stack { row(12, main.grow(), side.grow(false).align(.end)) }
    static func scroll(_ content: View) -> Scroller {
        let s = Scroller()
        s.child = content
        return s.growDown()
    }
    /// Scrolls up and down when its content is taller than `most`.
    static func scrollDown(_ content: View, _ most: CGFloat) -> Scroller {
        let s = Scroller()
        s.isNatural = true
        s.mostTall = most
        s.child = content
        return s
    }
    /// Scrolls sideways for long lines and stays as tall as its content, up to `most`.
    static func scrollCode(_ content: View, _ most: CGFloat = 0) -> Scroller {
        let s = Scroller(across: true, down: most > 0)
        s.isNatural = true
        s.mostTall = most
        s.child = content
        return s
    }
    /// Its content is made when it is first opened.
    static func disclosure(_ words: String, _ content: @escaping () -> View) -> Expander {
        let e = Expander(words)
        e.onOpen { [weak e] in
            guard let e, e.isOpen, e.child == nil else { return }
            let c = content()
            c.margins.top = 8
            e.child = c
        }
        return e
    }
    /// One empty state everywhere: the page's icon, a title, a sentence, and at most one thing to do.
    static func empty(_ icon: String, _ words: String, _ more: String, _ action: View? = nil, compact: Bool = false) -> Stack {
        let heading = compact ? strong(words) : text(words, "title-3")
        let body = compact ? hint(more) : text(more, "dim-label")
        action?.align(.center).margins.top = 12
        for l in [heading, body] { l.centered().most(chars: 46).align(.center) }
        body.isVisible = !more.isEmpty
        let m: CGFloat = compact ? 12 : 24
        return col(compact ? 4 : 10, quietIcon(icon, compact ? 24 : 52).align(.center), heading, body, action)
            .align(.center, .center).growDown(!compact).margin(m, m, m)
    }
    static func space() -> Stack { row(0).grow() }

    // MARK: Input

    /// A choice from a short list; `act` is told the value picked.
    static func choice(_ options: [(String, String)], _ current: String, _ act: @escaping (String) -> Void) -> DropDown {
        let d = DropDown(options.map(\.1))
        d.selected = options.firstIndex { $0.0 == current }
        d.onPick { [weak d] in if let i = d?.selected, options.indices.contains(i) { act(options[i].0) } }
        return d.align(.start, .center)
    }
    /// A labelled field.
    static func field(_ label: String, _ input: View) -> Stack { col(4, hint(label), input.called(label)) }

    // MARK: Names

    static func since(_ started: Int) -> String { span((nowMs() - started) / 1000) }
    static func provider(_ id: String) -> String {
        switch id {
        case "codex": return "Codex"
        case "claude": return "Claude"
        case "gemini": return "Gemini"
        case "manual": return tr("kit-by-hand")
        default: return id
        }
    }
    static func effortName(_ effort: String) -> String {
        if effort.isEmpty { return tr("tasks-default-effort") }
        return ["minimal", "low", "medium", "high", "xhigh", "max"].contains(effort) ? tr("effort-\(effort)") : effort
    }
    static func agentModel(_ id: String, _ model: String) -> String {
        let model = model.trimmingCharacters(in: .whitespaces)
        if id.isEmpty { return "" }
        if ["manual", "human", "user"].contains(id) { return tr("tasks-you") }
        return model.isEmpty ? provider(id) : "\(provider(id)) \(model)"
    }
    /// Who does a stage and who checks it, in one line.
    static func duty(_ doer: String, _ reviewerJob: String, _ checker: String) -> String {
        let you = tr("tasks-you")
        var parts: [String] = []
        if !doer.isEmpty { parts.append(doer == you ? tr("kit-you-implement") : tr("kit-implements", ["who": data(doer)])) }
        if checker == you {
            parts.append(tr("kit-you-review"))
        } else if !checker.isEmpty {
            parts.append(
                !reviewerJob.isEmpty && reviewerJob != you
                    ? tr("kit-job-reviews", ["job": data(reviewerJob), "checker": data(checker)])
                    : tr("kit-reviews", ["who": data(checker)]))
        }
        return parts.joined(separator: tr("kit-duty-sep"))
    }
    /// The icons the background service names in a task's log.
    static func glyph(_ name: String) -> String {
        [
            "command": "terminal", "edit": "pencil", "gear": "gearshape", "search": "magnifyingglass", "pulse": "bolt",
            "blocked": "nosign", "shield": "checkmark.shield", "test": "checklist", "play": "play.fill", "diff": "doc.text",
            "delivery": "shippingbox", "check": "checkmark", "return": "arrow.uturn.backward", "alert": "exclamationmark.triangle",
            "stop": "stop.fill", "handoff": "arrowshape.turn.up.right", "link": "link", "info": "info.circle", "chat": "bubble.left",
            "history": "clock.arrow.circlepath", "user": "person.crop.circle",
        ][name] ?? "circle.fill"
    }

    // MARK: Pages

    /// The top of a page, in line with its cards: how much there is and what can be done with all of it. The window's own
    /// title already says which page it is.
    static func pageHead(_ width: CGFloat, _ left: View, _ side: View? = nil) -> View {
        Clamp(row(12, left.grow().align(nil, .center), side).margin(12, 20, 4), most: width + 40)
    }
    /// Cards in one column of a readable width, in the middle of the page.
    static func pageBody(_ content: View, _ width: CGFloat) -> Scroller {
        scroll(Clamp(content.margin(8, 20, 20), most: width + 40))
    }
    /// A page whose side panel stands beside the rest, or below it when the page is narrower than `least`.
    static func beside(_ main: View, _ side: View, panel: CGFloat, width: CGFloat, gap: CGFloat, least: CGFloat) -> Scroller {
        pageBody(Beside(main, side, width: panel, gap: gap, least: least), width)
    }
}

/// Several lines of the person's own words, in a box.
final class Area: Stack {
    let view: Writing
    init(_ value: String = "", placeholder: String = "", least: CGFloat, most: CGFloat) {
        view = Writing(value, placeholder: placeholder, least: least, most: most)
        super.init(down: true, 0)
        add(view)
        wear("area")
    }
    override func call(_ words: String) { view.call(words) }
    var text: String {
        get { view.text }
        set { view.text = newValue }
    }
    var trimmed: String { view.trimmed }
    func onChange(_ act: @escaping () -> Void) { view.onChange(act) }
}
