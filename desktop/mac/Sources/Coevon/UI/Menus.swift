// Menus, the ones of the window as well as the ones of a right click.

import AppKit
import CoevonCore

@MainActor enum MenuLine {
    struct Item {
        var icon: String
        var text: String
        var tip = ""
        var isOn = true
        /// The keys that do the same, as "Ctrl+Shift+F" is written on the other systems.
        var keys = ""
        var act: () -> Void
    }
    case item(Item)
    case line
    case more(String, [MenuLine])

    /// In place of a picture: this one is the one in use.
    static let check = "checkmark"

    static func item(_ icon: String, _ text: String, keys: String = "", tip: String = "", when: Bool = true, _ act: @escaping () -> Void)
        -> MenuLine {
        .item(Item(icon: icon, text: text, tip: tip, isOn: when, keys: keys, act: act))
    }
}

/// A line of a menu that does something. It keeps what it does.
@MainActor private final class Order: NSObject {
    let act: () -> Void
    init(_ act: @escaping () -> Void) { self.act = act }
    @objc func chosen(_ sender: Any?) {
        // The menu has closed by then.
        later(act)
    }
}
@MainActor extension NSMenuItem {
    static func does(_ words: String, _ act: @escaping () -> Void) -> NSMenuItem {
        let to = Order(act)
        let i = NSMenuItem(title: words, action: #selector(Order.chosen(_:)), keyEquivalent: "")
        // A menu item does not keep its target, so the target is kept as what it stands for.
        i.target = to
        i.representedObject = to
        return i
    }
}

enum Keys {
    /// "Ctrl+Shift+F" as a Mac has it: the key itself and what is held with it.
    static func read(_ words: String) -> (key: String, held: NSEvent.ModifierFlags)? {
        var held: NSEvent.ModifierFlags = []
        var last = ""
        for part in words.split(separator: "+").map({ $0.trimmingCharacters(in: .whitespaces) }) {
            switch part {
            case "Ctrl": held.insert(.command)
            case "Shift": held.insert(.shift)
            case "Alt": held.insert(.option)
            default: last = part
            }
        }
        switch last {
        case "Enter": return ("\r", held)
        case "F1": return ("/", [.command, .shift])
        case "F5": return ("r", .command)
        default: return last.count == 1 ? (last.lowercased(), held) : nil
        }
    }
}

@MainActor extension NSMenu {
    static func of(_ lines: [MenuLine]) -> NSMenu {
        let m = NSMenu()
        m.autoenablesItems = false
        m.add(lines)
        return m
    }
    func add(_ lines: [MenuLine]) {
        for l in lines {
            switch l {
            case .line: addItem(.separator())
            case .more(let text, let inner):
                let i = NSMenuItem(title: text, action: nil, keyEquivalent: "")
                i.submenu = .of(inner)
                addItem(i)
            case .item(let it):
                let i = NSMenuItem.does(it.text, it.act)
                i.isEnabled = it.isOn
                if it.icon == MenuLine.check {
                    i.state = .on
                } else if !it.icon.isEmpty {
                    i.image = symbol(it.icon, 13)
                }
                if !it.tip.isEmpty { i.toolTip = it.tip }
                if let k = Keys.read(it.keys) {
                    i.keyEquivalent = k.key
                    i.keyEquivalentModifierMask = k.held
                }
                addItem(i)
            }
        }
    }
}

/// A menu whose lines are worked out each time it opens.
final class LiveMenu: NSMenu, NSMenuDelegate {
    private var fill: () -> [MenuLine] = { [] }
    convenience init(_ title: String, _ fill: @escaping () -> [MenuLine]) {
        self.init(title: title)
        self.fill = fill
        autoenablesItems = false
        delegate = self
    }
    func menuNeedsUpdate(_ menu: NSMenu) {
        removeAllItems()
        add(fill())
    }
}

extension View {
    /// Opens a menu at a place in this part, or just below it.
    func popMenu(at: CGPoint? = nil, _ lines: [MenuLine]) {
        // A menu goes on until something is picked, so it is not opened in the middle of something else.
        later { [self] in
            _ = NSMenu.of(lines).popUp(positioning: nil, at: at ?? CGPoint(x: 0, y: size.height + 4), in: ns)
        }
    }
}
