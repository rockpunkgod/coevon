// Hints for the first time: what the map is for, what to do once something is picked, and where a task says whose turn it
// is. Each is said once.

import CoevonCore

@MainActor enum Tips {
    private static var open: (key: String, popover: Popover)?
    // The map finds its place first, so a hint never points at something still moving.
    private static let soon = Delay(700) { look() }

    static func afterRefresh() { if Programs.setting("ARCHMAP_TIPS") != "0", due != nil { soon.restart() } }

    private static var due: String? {
        guard let d = app.data, !app.isDialogOpen else { return nil }
        func isNew(_ key: String) -> Bool { !app.choices.tips.contains(key) }
        if app.isOnMap, !app.sel.isEmpty, isNew("selection"), !app.pages.graph.drill.isInside { return "selection" }
        if app.view == "graph", !d.nodes.isEmpty, isNew("map") { return "map" }
        if app.view == "tasks", isNew("task"), app.pages.tasks.now?.isOnShow == true { return "task" }
        return nil
    }
    private static func look() {
        guard let key = due else { return }
        if let open, open.popover.isShown {
            if open.key != key {
                open.popover.popdown()
                soon.restart()
            }
            return
        }
        let (target, title, text): (View?, String, String)
        switch key {
        case "map": (target, title, text) = (app.chrome.commands, "tips-click-step-try", "tips-right-pane-says-what")
        case "task": (target, title, text) = (app.pages.tasks.now, "tasks-what-do-now", "tasks-who-s-next-which")
        default: (target, title, text) = (app.chrome.selection.root, "tips-once-selected", "tips-you-can-ask-what")
        }
        guard let target, target.isOnShow, target.size.width > 0 else { return }
        let p = Popover()
        let close = Kit.ghost("", tr("library-close")) { [weak p] in p?.popdown() }.align(.end)
        p.setChild(col(6, Kit.strong(tr(title)), Kit.text(tr(text)).most(chars: 40), close))
        // It stays while the person tries what it says.
        p.stays()
        p.onClosed { later { open = nil } }
        p.popup(target)
        open = (key, p)
        app.choices.tips.append(key)
        app.saveWindow()
    }
    /// The hint points at a page that is going away, or at a selection that is gone.
    static func close() { open?.popover.popdown() }
}
