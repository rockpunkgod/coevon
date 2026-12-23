// The window's keys, and the list of them.

import AppKit
import CoevonCore

@MainActor enum Shortcuts {
    private static var listens: Any?
    static func listen() {
        listens = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { e in
            MainActor.assumeIsolated { pressed(e) } ? nil : e
        }
        Groups.takeDrops()
    }

    /// The digit on the key by its place on the keyboard, whatever the layout or the keys held make of it.
    private static func digit(_ e: NSEvent) -> Int? {
        let (row, pad): ([UInt16], [UInt16]) = ([18, 19, 20, 21, 23, 22, 26, 28, 25], [83, 84, 85, 86, 87, 88, 89, 91, 92])
        return (row.firstIndex(of: e.keyCode) ?? pad.firstIndex(of: e.keyCode)).map { $0 + 1 }
    }

    private static func pressed(_ e: NSEvent) -> Bool {
        // A panel over the window has keys of its own, and so has another window.
        if app.isDialogOpen || e.window !== app.window { return false }
        let (key, m) = (Key(e), Mods(e.modifierFlags))
        let (cmd, shift, alt, ctrl) = (m.command, m.shift, m.option, m.control)
        let (chrome, pages) = (app.chrome, app.pages)
        let within = app.window.firstResponder as? NSView
        let text = within as? NSTextView
        // Words that can be picked out also have an editor, which is not for typing.
        let typing = text?.isEditable == true
        let isOpen = app.data != nil

        if cmd, !alt, !ctrl, !typing, Groups.isTrayShown, key == .char("z") {
            Groups.undoTray(!shift)
            return true
        }
        if cmd, !shift, !alt, !ctrl, key == .char("[") || key == .char("]") {
            let back = key == .char("[")
            if back, app.view == "graph", pages.graph.drill.isInside {
                pages.graph.drill.up()
                return true
            }
            if Groups.walk(back ? -1 : 1) { return true }
        }
        if alt, !cmd, !ctrl, !typing, isOpen, let n = digit(e), n <= 6 {
            switch app.view {
            case "todo": return pages.todo.toggle(n - 1)
            case "tasks": return pages.tasks.toggle(n - 1)
            default: return pages.details.toggle(n - 1)
            }
        }
        if cmd, !ctrl, let n = digit(e) {
            if alt { return Groups.open(nth: n - 1) }
            let views = app.views
            if isOpen, !shift, views.indices.contains(n - 1) {
                app.turn(to: views[n - 1])
                return true
            }
        }
        if ctrl, key == .tab {
            cycle(shift ? -1 : 1)
            return true
        }
        if cmd, !alt, !ctrl {
            switch key {
            case .char("f"): if shift { Groups.showLibrary() } else { chrome.startSearch() }
            case .char("n") where isOpen && app.isStrict: app.openChat("Business")
            case .char("j"): chrome.toggleDecisions()
            case .char("i") where isOpen && !typing: chrome.togglePane()
            case .char("o"): Entry.start()
            case .char("/") where shift, .char("?") where shift: show()
            case .char("r"): Task { await app.reload() }
            case .enter:
                // Elsewhere it would quietly add whatever is still selected on the map.
                if !app.isOnMap || chrome.isOnChat && chrome.isInPane(within) { return false }
                Task { await app.addToTodo() }
            default: return map(e, key, m, text, typing: typing)
            }
            return true
        }
        return map(e, key, m, text, typing: typing)
    }

    /// Keys that mean something only where nothing is typed.
    private static func map(_ e: NSEvent, _ key: Key, _ m: Mods, _ text: NSTextView?, typing: Bool) -> Bool {
        let (cmd, alt, ctrl) = (m.command, m.option, m.control)
        let (chrome, pages) = (app.chrome, app.pages)
        if typing {
            guard key == .escape, chrome.isSearching else { return false }
            if app.query.isEmpty, chrome.search.text.isEmpty {
                // Nothing to clear: the keyboard goes back to the page.
                pages.focus(app.view)
                return true
            }
            chrome.clearSearch()
            app.search("")
            return true
        }
        if cmd, m.shift, key == .char("c") {
            pages.todo.copySelected()
            return true
        }
        guard app.isOnMap else { return false }
        let hasSel = !app.sel.isEmpty
        let focus = app.picked.focus
        switch key {
        // Words of their own that are picked out are copied instead.
        case .char("c") where cmd && hasSel && (text?.selectedRange.length ?? 0) == 0:
            app.copyBrief()
            return true
        case .char("a") where cmd:
            guard let focus, app.data?.isStep(focus) == true else { return false }
            app.selectStage(of: focus)
            return true
        case .char("d") where !cmd && !alt && !ctrl && hasSel, .char("u") where !cmd && !alt && !ctrl && hasSel:
            app.set(trace: key == .char("d") ? "down" : "up")
            return true
        case .escape:
            app.clearAll()
            return true
        default: break
        }
        guard app.view == "graph", chrome.isInPage(app.window.firstResponder as? NSView) else { return false }
        if ctrl, key == .enter, let focus {
            pages.graph.openMenuInMiddle(focus)
            return true
        }
        // The space bar with the command key is the system's own, so adding to the selection has the option key.
        let adds = cmd || alt && key == .space
        return !ctrl && (!alt || adds) && pages.graph.press(key, shift: m.shift, adds: adds)
    }

    /// Search, the page and the pane, one after the other.
    private static func cycle(_ step: Int) {
        let chrome = app.chrome
        let within = app.window.firstResponder as? NSView
        let zones = chrome.isPaneOpen ? 3 : 2
        let now = chrome.isSearching ? 0 : within == nil ? nil : chrome.isInPage(within) ? 1 : chrome.isInPane(within) ? 2 : nil
        let next = now.map { ($0 + step + zones) % zones } ?? (step > 0 ? 0 : zones - 1)
        switch next {
        case 0: chrome.startSearch()
        case 1: app.pages.focus(app.view)
        default: if chrome.isOnChat { app.pages.chat.focusInput() } else { app.pages.details.focusFirst() }
        }
    }

    /// Every key, or the gesture that does the same, and what it does.
    static func show() {
        // The same keys as on the other systems, said and placed as on a Mac.
        var adds = tr("main-ctrl-click-ctrl-space")
        if let last = adds.lastIndex(of: "⌘") { adds.replaceSubrange(last...last, with: "⌥") }
        let rows = [
            ("⌘F", "main-search"), ("Esc", "main-clear-search-trace-selection"), ("⌘1 … 7", "main-map-flow-interfaces-do"),
            ("⌥⌘1 … 9", "main-repo-group-s-repositories"), ("⇧⌘F", "main-find-in-repo-group"), ("⌘[ / ⌘]", "main-back-previous-or-next"),
            ("↑↓←→", "main-move-between-steps"), ("⌥1 … 6", "main-open-or-close-current"), ("⌘N", "title-business"),
            ("⌘J", "title-decisions-tip"), (tr("main-shift-arrow-keys-shift"), "main-select-run-flow"), (adds, "main-add-selection-one-at"),
            ("⌘A", "main-select-whole-stage"), ("D / U", "main-trace-downstream-upstream"), ("⌘C", "details-copy-change-order"),
            ("⌘↩", "main-add-do-list-in"), ("⇧⌘C", "main-copy-ticked-do-items"), ("⌘I", "main-show-or-hide-right"),
            ("⌘O", "main-open-another-map"), ("⌘R", "main-read-map-again"), ("⌃⇥", "main-move-between-search-content"),
            ("⇧⌘/", "menu-keys"), ("⌃↩", "main-context-menu"), (tr("main-map-drag-wheel"), "main-pan-shift-wheel-sideways"),
            (tr("main-map-ctrl-wheel-0"), "main-zoom-fit-window"), (tr("main-map-double-click-empty"), "main-fit-window"),
            ("⌘Z / ⇧⌘Z", "tray-undo-tip"),
        ]
        let g = Grid(18, 8)
        for (i, (keys, does)) in rows.enumerated() {
            g.attach(Kit.strong(keys).align(nil, .start), 0, i)
            g.attach(Kit.text(tr(does)), 1, i)
        }
        let p = Panel(tr("menu-keys"), width: 560)
        p.content.add(g)
        app.present(p)
    }
}
