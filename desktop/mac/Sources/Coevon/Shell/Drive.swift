#if DEBUG
// Goes through the window as a person would, from a list of steps in a file, and takes pictures of it. For the checks on a
// real Mac only: a released program does not have this.
//
// One step a line. A name is what is read out for a control, `@key` for the words of that key in the language shown.
// `click NAME`, `twice NAME`, `menu NAME`, `pick NAME` (from the menu bar), `at X Y`, `press cmd+shift+1`, `type WORDS`,
// `see NAME`, `gone NAME`, `wait MS`, `size W H`, `dark`, `light`, `shot NAME`, `names`.

import AppKit
import CoevonCore

@MainActor enum Drive {
    static func start() {
        guard let file = Programs.setting("ARCHMAP_DRIVE"), let steps = try? String(contentsOfFile: file, encoding: .utf8) else { return }
        let out = URL(fileURLWithPath: Programs.setting("ARCHMAP_DRIVE_OUT") ?? ".")
        setvbuf(stdout, nil, _IOLBF, 0)
        go {
            // Started from a script, macOS leaves it behind whatever was in front.
            NSApplication.shared.activate(ignoringOtherApps: true)
            await wait(2500)
            var wrong = 0
            for line in steps.split(whereSeparator: \.isNewline).map({ String($0).trimmed }) where !line.isEmpty && !line.hasPrefix("#") {
                let parts = line.split(separator: " ", maxSplits: 1).map(String.init)
                let ok = await step(parts[0], parts.count > 1 ? parts[1].trimmed : "", out)
                print(ok ? "ok  " : "FAIL", line)
                if !ok {
                    wrong += 1
                    names()
                }
            }
            print("done, \(wrong) wrong")
            exit(wrong > 0 ? 1 : 0)
        }
    }

    private static func step(_ what: String, _ rest: String, _ out: URL) async -> Bool {
        let words = rest.hasPrefix("@") ? tr(String(rest.dropFirst())) : rest
        let numbers = rest.split(separator: " ").compactMap { Double($0) }.map { CGFloat($0) }
        switch what {
        case "wait": await wait(Int(numbers[0]))
        case "click", "twice", "menu":
            guard let found = await findSoon(words) else { return false }
            mouse(found.window, found.at, what)
            await wait(500)
        case "at":
            let w = app.window
            mouse(w, CGPoint(x: numbers[0], y: (w.contentView?.frame.height ?? 0) - numbers[1]), "click")
            await wait(500)
        case "pick":
            guard let m = NSApplication.shared.mainMenu, pick(m, words) else { return false }
            await wait(700)
        case "see": return await findSoon(words) != nil
        case "gone":
            for _ in 0..<120 {
                if find(words) == nil { return true }
                await wait(500)
            }
            return false
        case "press":
            press(rest)
            await wait(500)
        case "type":
            // Whatever has the keyboard takes words, or passes them on.
            guard let r = front.firstResponder else { return false }
            r.insertText(words)
            await wait(300)
        case "size":
            app.window.setContentSize(NSSize(width: numbers[0], height: numbers[1]))
            await wait(500)
        case "dark", "light":
            NSApplication.shared.appearance = NSAppearance(named: what == "dark" ? .darkAqua : .aqua)
            await wait(700)
        case "shot": return await shot(out.appendingPathComponent("\(rest).png"))
        case "names": names()
        default: return false
        }
        return true
    }

    /// Does what the item of that name in the menu bar does, unless it is greyed out.
    private static func pick(_ m: NSMenu, _ words: String) -> Bool {
        m.delegate?.menuNeedsUpdate?(m)
        m.update()
        for (n, i) in m.items.enumerated() {
            if let under = i.submenu {
                if pick(under, words) { return true }
            } else if i.title == words, i.isEnabled {
                m.performActionForItem(at: n)
                return true
            }
        }
        return false
    }
    /// The sheet, panel or window that is in front.
    private static var front: NSWindow { NSApplication.shared.keyWindow ?? Dialog.topWindow }

    /// A name on the screen, its window, its middle, and whether it is only there to be read.
    private struct Named {
        var words: String
        var window: NSWindow
        var at: CGPoint
        var onlyReads: Bool
    }
    private static func findSoon(_ words: String) async -> Named? {
        for _ in 0..<40 {
            if let f = find(words) { return f }
            await wait(250)
        }
        return nil
    }
    /// What has that name, or else what contains it, in the window in front first.
    private static func find(_ words: String) -> Named? {
        // What can be used goes before words that only read the same, and what says the fewest words besides before the list
        // around it.
        func rank(_ n: Named) -> (Int, Int, Int) { (n.words == words ? 0 : 1, n.onlyReads ? 1 : 0, n.words.count) }
        return everything().filter { $0.words.contains(words) }.min { rank($0) < rank($1) }
    }
    private static func everything() -> [Named] {
        // `orderedWindows` leaves out sheets and popovers.
        let shown = NSApplication.shared.windows.filter { $0.isVisible && $0 !== app.window && $0 !== front }
        var all: [Named] = []
        for w in (front === app.window ? [] : [front]) + shown + [app.window] {
            // The toolbar and the title stand beside the content, in the frame around both.
            guard var v = w.contentView else { continue }
            while let up = v.superview { v = up }
            gather(v, w, &all)
        }
        return all
    }
    private static func gather(_ v: NSView, _ w: NSWindow, _ all: inout [Named]) {
        if v.isHidden { return }
        // Since macOS 14 a view that does not clip says that more than itself can be seen.
        let seen = v.visibleRect.intersection(v.bounds)
        if seen.width > 0.5, seen.height > 0.5 {
            let onlyReads = (v as? NSTextField)?.isEditable == false
            func add(_ words: String?, _ r: CGRect) {
                guard let words, !words.isEmpty else { return }
                all.append(Named(words: words, window: w, at: v.convert(CGPoint(x: r.midX, y: r.midY), to: nil), onlyReads: onlyReads))
            }
            switch v {
            case let s as NSSegmentedControl:
                let part = v.bounds.width / CGFloat(max(1, s.segmentCount))
                for i in 0..<s.segmentCount { add(s.label(forSegment: i), CGRect(part * CGFloat(i), 0, part, v.bounds.height)) }
            case let t as NSTextField: for words in [t.accessibilityLabel(), t.stringValue, t.placeholderString] { add(words, seen) }
            case let t as NSTextView: for words in [t.accessibilityLabel(), t.string] { add(words, seen) }
            case let b as NSButton: for words in [b.title, b.accessibilityLabel()] { add(words, seen) }
            case is HostView, is NSControl: add(v.accessibilityLabel(), seen)
            default: break
            }
        }
        v.subviews.forEach { gather($0, w, &all) }
    }
    private static func names() {
        for n in everything() {
            let words = n.words.replacingOccurrences(of: "\n", with: " / ").prefix(90)
            print("     [\(n.window.windowNumber)] \(Int(n.at.x)),\(Int(n.at.y)) \(words)")
        }
    }

    private static func mouse(_ w: NSWindow, _ at: CGPoint, _ how: String) {
        if how == "click" {
            // AppKit's own buttons follow the real pointer while it is down, which stays where it was.
            var hit = w.contentView?.superview?.hitTest(at)
            while let v = hit {
                if let b = v as? NSButton { return b.performClick(nil) }
                hit = v.superview
            }
        }
        for n in 1...(how == "twice" ? 2 : 1) {
            for kind in how == "menu" ? [NSEvent.EventType.rightMouseDown, .rightMouseUp] : [.leftMouseDown, .leftMouseUp] {
                let e = NSEvent.mouseEvent(
                    with: kind, location: at, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
                    windowNumber: w.windowNumber, context: nil, eventNumber: 0, clickCount: n, pressure: 1)
                if let e { NSApplication.shared.postEvent(e, atStart: false) }
            }
        }
    }
    /// `cmd+shift+1`, `down`, `esc`.
    private static func press(_ keys: String) {
        var flags: NSEvent.ModifierFlags = []
        var last = ""
        for k in keys.split(separator: "+").map(String.init) {
            switch k {
            case "cmd": flags.insert(.command)
            case "shift": flags.insert(.shift)
            case "alt": flags.insert(.option)
            case "ctrl": flags.insert(.control)
            default: last = k
            }
        }
        let named: [String: (String, UInt16)] = [
            "esc": ("\u{1b}", 53), "return": ("\r", 36), "tab": ("\t", 48), "space": (" ", 49), "up": ("\u{f700}", 126),
            "down": ("\u{f701}", 125), "left": ("\u{f702}", 123), "right": ("\u{f703}", 124),
        ]
        let digits: [UInt16] = [18, 19, 20, 21, 23, 22, 26, 28, 25]
        let (words, code) = named[last] ?? (last, Int(last).flatMap { digits.indices.contains($0 - 1) ? digits[$0 - 1] : nil } ?? 0)
        for kind in [NSEvent.EventType.keyDown, .keyUp] {
            let e = NSEvent.keyEvent(
                with: kind, location: .zero, modifierFlags: flags, timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: front.windowNumber, context: nil, characters: words, charactersIgnoringModifiers: words, isARepeat: false,
                keyCode: code)
            if let e { NSApplication.shared.postEvent(e, atStart: false) }
        }
    }

    /// The window and what lies over it as the screen has them, or what each window draws of itself when the system does not
    /// allow that.
    private static func shot(_ to: URL) async -> Bool {
        await wait(400)
        // Counted from the top left of the first screen, a little around the window.
        let (at, top) = (app.window.frame, NSScreen.screens.first?.frame.height ?? 0)
        let part = [at.minX - 12, top - at.maxY - 12, at.width + 24, at.height + 24].map { "\($0)" }.joined(separator: ",")
        let taken = await aside { () -> Bool in
            let p = Programs.make("/usr/sbin/screencapture", ["-x", "-R", part, to.path])
            guard (try? p.run()) != nil else { return false }
            p.waitUntilExit()
            return p.terminationStatus == 0 && isFile(to.path)
        }
        if taken { return true }
        print("     the screen can't be captured, so the window draws itself")
        var all = true
        for (n, w) in NSApplication.shared.windows.filter(\.isVisible).enumerated() {
            guard let v = w.contentView?.superview ?? w.contentView, let b = v.bitmapImageRepForCachingDisplay(in: v.bounds) else { continue }
            v.cacheDisplay(in: v.bounds, to: b)
            let name = w === app.window ? to : to.deletingPathExtension().appendingPathExtension("\(n).png")
            all = (try? b.representation(using: .png, properties: [:])?.write(to: name)) != nil && all
        }
        return all
    }
}
#endif
