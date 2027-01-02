// The menu bar: everything the window can do, where a Mac keeps it.

import AppKit
import CoevonCore

@MainActor enum MenuBar {
    /// A line the system or whatever has the keyboard answers.
    private static func system(_ m: NSMenu, _ words: String, _ act: Selector, _ key: String = "", _ held: NSEvent.ModifierFlags = .command) {
        let i = NSMenuItem(title: tr(words), action: act, keyEquivalent: key)
        i.keyEquivalentModifierMask = held
        m.addItem(i)
    }
    private static func hang(_ m: NSMenu, on bar: NSMenu) {
        let i = NSMenuItem(title: m.title, action: nil, keyEquivalent: "")
        i.submenu = m
        bar.addItem(i)
    }
    private static func check(_ on: Bool) -> String { on ? MenuLine.check : "" }

    static func build() {
        let program = NSApplication.shared
        let bar = NSMenu()

        let own = NSMenu(title: tr("app-name"))
        system(own, "mac-menu-about", #selector(NSApplication.orderFrontStandardAboutPanel(_:)))
        own.addItem(.separator())
        let services = NSMenu(title: tr("mac-menu-services"))
        hang(services, on: own)
        program.servicesMenu = services
        own.addItem(.separator())
        system(own, "mac-menu-hide", #selector(NSApplication.hide(_:)), "h")
        system(own, "mac-menu-others", #selector(NSApplication.hideOtherApplications(_:)), "h", [.command, .option])
        system(own, "mac-menu-all", #selector(NSApplication.unhideAllApplications(_:)))
        own.addItem(.separator())
        system(own, "mac-menu-quit", #selector(NSApplication.terminate(_:)), "q")
        hang(own, on: bar)

        hang(LiveMenu(tr("mac-menu-file"), file), on: bar)

        let edit = NSMenu(title: tr("mac-menu-edit"))
        system(edit, "mac-menu-undo", Selector(("undo:")), "z")
        system(edit, "mac-menu-redo", Selector(("redo:")), "z", [.command, .shift])
        edit.addItem(.separator())
        system(edit, "mac-menu-cut", #selector(NSText.cut(_:)), "x")
        system(edit, "mac-menu-copy", #selector(NSText.copy(_:)), "c")
        system(edit, "mac-menu-paste", #selector(NSText.paste(_:)), "v")
        system(edit, "mac-menu-delete", #selector(NSText.delete(_:)))
        system(edit, "mac-menu-select", #selector(NSText.selectAll(_:)), "a")
        edit.addItem(.separator())
        edit.add([
            .item("", tr("main-search"), keys: "Ctrl+F") { app.chrome.startSearch() },
            .item("", tr("main-find-in-repo-group"), keys: "Ctrl+Shift+F", Groups.showLibrary),
        ])
        hang(edit, on: bar)

        hang(LiveMenu(tr("mac-menu-view"), view), on: bar)
        hang(LiveMenu(tr("mac-menu-project"), project), on: bar)

        let window = NSMenu(title: tr("mac-menu-window"))
        system(window, "mac-menu-minimize", #selector(NSWindow.performMiniaturize(_:)), "m")
        system(window, "mac-menu-zoom", #selector(NSWindow.performZoom(_:)))
        window.addItem(.separator())
        system(window, "mac-menu-front", #selector(NSApplication.arrangeInFront(_:)))
        hang(window, on: bar)
        program.windowsMenu = window

        let help = NSMenu(title: tr("mac-menu-help"))
        help.add([.item("", tr("menu-keys"), keys: "F1", Shortcuts.show)])
        hang(help, on: bar)
        program.helpMenu = help

        program.mainMenu = bar
    }

    static func recent() -> [MenuLine] {
        app.recent.filter { r in !(samePath(r.map, app.map ?? "") && r.repo == app.chosenRepo) }.prefix(10).map { r in
            let tip = r.repo.map { tr("main-code-repository", ["label": r.label, "repo": $0]) } ?? r.label
            return .item("", App.folderName(r.map, r.repo), tip: tip) { go { await app.open(r.map, repo: r.repo) } }
        }
    }
    static func openItems() -> [MenuLine] {
        [
            .item("folder", tr("menu-open-project"), keys: "Ctrl+O", tip: tr("menu-open-project-tip")) { Entry.start() },
            .item("arrow.up.forward.square", tr("menu-open-map"), tip: tr("menu-open-map-tip")) {
                go { if let f = await app.pickFile(tr("menu-open-map"), kinds: ["json"]) { await app.open(f) } }
            },
        ]
    }
    /// What the project's name opens.
    static func projects() -> [MenuLine] {
        let own = Groups.menu() + recent()
        return own + (own.isEmpty ? [] : [.line]) + openItems()
    }

    private static func file() -> [MenuLine] {
        var out = openItems()
        let recent = recent()
        if !recent.isEmpty { out += [.line] + recent }
        out.append(.line)
        if let map = app.map {
            out += [
                .item("arrow.clockwise", tr("menu-reload"), keys: "F5") { go { await app.reload() } },
                .item("folder.badge.gearshape", tr("menu-choose-repo"), tip: tr("menu-choose-repo-tip")) {
                    go { if let repo = await app.pickFolder(tr("menu-choose-repo")) { await app.open(map, repo: repo) } }
                },
                .item("magnifyingglass", tr("menu-reveal")) { app.showInFiles(map) },
                .line,
            ]
        }
        return out + [.item("", tr("mac-menu-close"), keys: "Ctrl+W") { app.window.performClose(nil) }]
    }
    private static func view() -> [MenuLine] {
        let (open, c) = (app.data != nil, app.choices)
        var out = [MenuLine.item(check(app.view == "guide"), tr("nav-guide"), when: open) { app.turn(to: "guide") }]
        out += app.views.enumerated().map { n, v in
            .item(check(app.view == v), tr("nav-\(v)"), keys: "Ctrl+\(n + 1)", when: open) { app.turn(to: v) }
        }
        out += [
            .line,
            .item("sidebar.leading", tr("mac-menu-sidebar"), keys: "Ctrl+Alt+S") { app.chrome.toggleSide() },
            .item("sidebar.trailing", tr("main-show-or-hide-right"), keys: "Ctrl+I", when: open) { app.chrome.togglePane() },
            .line,
        ]
        let themes = [("", "menu-theme-system"), ("light", "menu-theme-light"), ("dark", "menu-theme-dark")]
        out.append(.more(tr("menu-appearance"), themes.map { v, id in
            .item(check(c.theme == v), tr(id)) {
                app.choices.theme = v
                app.setTheme()
                app.saveWindow()
            }
        }))
        let motions = [("", "menu-motion-system"), ("on", "menu-motion-on"), ("reduced", "menu-motion-reduced")]
        out.append(.more(tr("menu-motion"), motions.map { v, id in
            .item(check(c.motion == v), tr(id)) {
                app.choices.motion = v
                app.saveWindow()
                app.refresh()
            }
        }))
        let languages = [("", tr("menu-language-system"))] + Words.languages.map { ($0.code, $0.name) }
        out.append(.more(tr("menu-language"), languages.map { code, name in
            .item(check(Words.choice == code), name) { app.set(language: code) }
        }))
        let mapLanguages = [("auto", tr("menu-map-language-auto"))] + Words.languages.map { ($0.code, $0.name) }
        out.append(.more(tr("menu-map-language"), mapLanguages.map { code, name in
            .item(check(c.mapLanguage == code), name) {
                app.choices.mapLanguage = code
                app.saveWindow()
                app.refresh()
            }
        }))
        return out
    }
    private static func project() -> [MenuLine] {
        let (on, open) = (app.host.isConnected, app.data != nil)
        var out = Groups.menu()
        if !out.isEmpty { out.append(.line) }
        if app.isStrict { out.append(.item("bubble.left", tr("title-business"), keys: "Ctrl+N", when: open) { app.openChat("Business") }) }
        func set(_ name: String, _ on: Bool) -> () -> Void { { app.send("setExtension", ["name": .string(name), "on": .bool(!on)]) } }
        return out + [
            .item("bell", tr("mac-menu-decisions"), keys: "Ctrl+J", when: app.project != nil) { app.chrome.showDecisions() },
            .line,
            .item("person.2", tr("menu-roles"), when: on && open, RolesPanel.show),
            .item("desktopcomputer", tr("menu-agents"), when: on && open, AgentsPanel.show),
            .item("questionmark.circle", tr("menu-activity"), when: on && open, { ActivityPanel.show() }),
            .line,
            .more(tr("menu-extensions"), [
                .item(check(app.isStrict), tr("menu-strict"), tip: tr("menu-strict-tip"), when: on, set("strict", app.isStrict)),
                .item(check(app.hasTeam), tr("menu-team"), tip: tr("nav-team-tip"), when: on, set("team", app.hasTeam)),
            ]),
        ]
    }
}
