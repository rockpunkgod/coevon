// Input that is kept as the person goes: notes, a choice with its label, a model's name, the limits of a round. Also the
// coloured box that says how something stands.

import AppKit
import CoevonCore

@MainActor enum Forms {
    typealias Save = @MainActor (String) async -> Bool

    /// How something stands: a colour, a title, a sentence, and more below when there is more.
    static func banner(_ tone: String, _ title: String, _ words: String, _ more: View? = nil) -> View {
        let icon = ["success": "checkmark", "warn": "exclamationmark.triangle", "danger": "xmark.octagon"][tone] ?? "info.circle"
        let picture = Kit.icon(icon).align(nil, .start).margin(2, 0, 0).wear(Kit.toneClass(tone))
        let body = col(6, Kit.strong(title), words.isEmpty ? nil : Kit.text(words), more).grow()
        return row(12, picture, body).wear("banner", "banner-\(tone.isEmpty ? "neutral" : tone)")
    }
    /// Two or more views of the same thing, one of them shown.
    static func tabs(_ words: [String], _ current: Int, _ act: @escaping (Int) -> Void) -> Segments {
        let s = Segments(words).align(.start, .center)
        s.selected = current
        s.onPick(act)
        return s
    }
    /// A choice with its label above it. A value that is not on the list is added to it, so nothing is changed by being shown.
    static func pick(_ label: String, _ options: [(String, String)], _ value: String, _ act: @escaping (String) -> Void) -> Stack {
        let all = options.contains { $0.0 == value } ? options : options + [(value, value)]
        return Kit.field(label, Kit.choice(all, value) { if $0 != value { act($0) } })
    }

    /// Keeps what is typed a moment after the last key, and at once when the person goes elsewhere.
    static func keep(_ area: Area, onlyOnLeave: Bool = false, _ save: @escaping Save) {
        var last = area.text
        let now = { [weak area] in
            guard let text = area?.text, text != last else { return }
            let before = last
            last = text
            go { if await !save(text) { last = before } }
        }
        let soon = Delay(500, now)
        area.onChange { [weak area] in
            guard let area else { return }
            if !area.view.isTyping { last = area.text } else if !onlyOnLeave { soon.restart() }
        }
        area.view.onLeave {
            soon.stop()
            now()
        }
        area.view.onGone(now)
    }

    /// A model's name: typed, or picked from the ones the agent's own program lists. A refused name goes back to the one
    /// kept.
    static func model(_ label: String, _ value: String, _ known: [String], _ save: @escaping Save) -> Stack {
        let e = Field(value, placeholder: tr("review-choose-or-type-model"))
        e.chars = 20
        var kept = value
        var turn = 0
        let send = { [weak e] in
            guard let e, e.trimmed != kept else { return }
            let before = kept
            kept = e.trimmed
            turn += 1
            let mine = turn
            go {
                if await !save(kept), turn == mine {
                    e.text = before
                    kept = before
                }
            }
        }
        e.onEnter(send)
        e.onLeave(send)
        if !known.isEmpty {
            e.more = Kit.iconButton("chevron.down", tr("review-choose-or-type-model")) { [weak e] in
                guard let e else { return }
                e.popMenu(
                    known.map { m in
                        .item(e.text == m ? MenuLine.check : "", m) {
                            e.text = m
                            send()
                        }
                    })
            }
        }
        return Kit.field(label, e)
    }
}

/// The most actions and minutes a round may take. Empty is no limit.
@MainActor final class Limits {
    typealias Bounds = (actions: Int?, minutes: Int?)
    let root: Stack
    private let actions, minutes: Field
    private var soon: [Delay] = []

    init(_ now: Bounds) {
        func one(_ n: Int?) -> Field {
            let e = Field(n.map(String.init) ?? "", placeholder: tr("tasks-no-limit")).grow(false).tipped(tr("tasks-leave-empty-for-no"))
            e.mostLetters = 6
            e.chars = 10
            // Only a number can be written.
            e.onChange { [weak e] in
                guard let e else { return }
                let digits = e.text.filter { $0.isASCII && $0.isNumber }
                if digits != e.text { later { e.text = digits } }
            }
            return e
        }
        (actions, minutes) = (one(now.actions), one(now.minutes))
        root = row(12, Kit.field(tr("tasks-most-actions"), actions), Kit.field(tr("tasks-most-minutes"), minutes))
    }
    var bounds: Bounds {
        get {
            func n(_ e: Field) -> Int? { Int(e.text).flatMap { $0 >= 1 ? $0 : nil } }
            return (n(actions), n(minutes))
        }
        set {
            for (e, n) in [(actions, newValue.actions), (minutes, newValue.minutes)] where !e.isTyping { e.text = n.map(String.init) ?? "" }
        }
    }
    func onChange(_ act: @escaping () -> Void) {
        for e in [actions, minutes] {
            let late = Delay(500, act)
            soon.append(late)
            e.onChange { late.restart() }
        }
    }
    static func json(_ b: Bounds) -> JSON { ["actions": b.actions.map(JSON.init) ?? .null, "minutes": b.minutes.map(JSON.init) ?? .null] }
}
