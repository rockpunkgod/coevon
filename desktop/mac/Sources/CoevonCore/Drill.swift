import Foundation

/// Below the map: the functions of a step, a stage, a file or an interface and how they call each other, placed as cards with
/// lines between them. The window makes the cards from its own controls.
public enum Drill {
    public static let cardW = 200.0
    public static let cardH = 60.0
    private static let gapX = 48.0, gapY = 12.0, pad = 32.0, headH = 28.0, foldH = 34.0

    /// Where a card leads.
    public enum To: Equatable {
        /// One level further in: what the background service is asked for.
        case into(JSON)
        /// The step before or after, in this one's place.
        case sibling(String)
        case module(String)
        case nowhere
    }
    public enum Look {
        case card
        /// The function everything else is about.
        case center
        case heading, hint, link
        /// Several functions behind one button.
        case folded
        /// Something the map names that the code no longer has.
        case gone
    }
    public struct Inside {
        public let label: String
        public let name: String
        public let target: JSON
    }
    public struct Card {
        public var key: String
        public var look: Look
        public var r: Box
        public var title: String
        public var sub: String
        public var detail = ""
        public var tip: String
        /// What is read out.
        public var name: String
        public var to: To
        public var inside: [Inside] = []
        /// Changed and not committed; an agent is changing it now.
        public var changed = false
        public var working = false
    }
    public enum Dash {
        case solid, handoff
        /// Worked out from types alone.
        case guess
    }
    public struct Line {
        public let from: Pt
        public let to: Pt
        public let dash: Dash
    }
    public struct Scene {
        public var cards: [Card] = []
        public var lines: [Line] = []
        public var width = 0.0
        public var height = 0.0
        public var summary = ""
        public var legend = ""
        public init() {}
    }

    private static func int(_ v: JSON, _ key: String) -> Int { v[key].int ?? 0 }
    private static func list(_ v: JSON, _ key: String) -> [JSON] { v[key].array ?? [] }
    private static func steps(_ f: JSON) -> [String] { f.strings("steps").filter { !$0.isEmpty } }

    public static func place(of f: JSON) -> String {
        let at = "\(fileName(f.text("file"))):\(int(f, "line"))"
        return steps(f).isEmpty ? at : tr("drill-text", ["join": joined(steps(f)), "at": at])
    }
    public static func target(_ f: JSON) -> JSON {
        ["kind": "function", "file": JSON(f.text("file")), "name": JSON(f.text("name")), "line": .int(int(f, "line"))]
    }
    public static func lines(of f: JSON) -> String {
        let a = int(f, "line"), b = int(f, "endLine")
        return b > a ? tr("drillin-lines", ["int": a, "int2": b]) : tr("drillin-line", ["int": a])
    }
    private static func guess(_ f: JSON) -> Bool { f["guess"] == true }
    /// How one function gets hold of another without calling it.
    public static func handoff(_ f: JSON, compact: Bool) -> String {
        let via = joined(f.strings("via").map { Words.current == "ar" ? "\u{2066}\($0)\u{2069}" : $0 })
        let said = via.isEmpty ? tr("drill-handoff-pointer") : tr("drill-handoff-via", ["via": via])
        if !guess(f) { return said }
        return compact ? "\(tr("drill-by-type")) · \(said)" : "\(said) · \(tr("drill-handoff-guess"))"
    }
    private static func changed(_ f: JSON) -> String {
        switch f.text("changed") {
        case "task": tr("drill-agent-changing")
        case "work": tr("group-dirty")
        default: ""
        }
    }

    private struct Build {
        let d: MapData?
        var s = Scene()

        @discardableResult
        mutating func put(_ card: Card, _ x: Double, _ y: Double) -> Int {
            var c = card
            c.r.x = x
            c.r.y = y
            s.width = max(s.width, x + cardW + pad)
            s.height = max(s.height, y + max(c.r.h, cardH) + pad)
            s.cards.append(c)
            return s.cards.count - 1
        }
        func card(_ look: Look, _ title: String, _ sub: String = "", name: String, tip: String = "", to: To = .nowhere) -> Card {
            let h =
                switch look {
                case .heading, .hint: headH - 4
                case .link, .folded: foldH
                default: cardH
                }
            return Card(key: name, look: look, r: Box(0, 0, cardW, h), title: title, sub: sub, tip: tip, name: name, to: to)
        }
        mutating func words(_ look: Look, _ words: String, _ x: Double, _ y: Double) { put(card(look, words, name: words), x, y) }

        func function(_ f: JSON, center: Bool = false, how: String? = nil) -> Card {
            let short = f.text("short"), place = place(of: f), changed = changed(f)
            let modules = joined(f.strings("modules").compactMap { d?.module($0)?.name })
            var name = tr("drill-function", ["shortName": short, "where": place])
            var tip = tr("drill-lines", ["str": f.text("name"), "str2": f.text("file"), "int": int(f, "line"), "int2": int(f, "endLine")])
            if !modules.isEmpty { tip += tr("drill-uses-interfaces", ["modules": modules]) }
            if !changed.isEmpty {
                name += tr("drill-text-2", ["changed": changed])
                tip += "\n\(changed)"
            }
            if let how {
                let full = handoff(f, compact: false)
                name += " · \(tr(how)) · \(full)"
                tip += "\n\(place)\n\(full)"
            } else if !center {
                name += tr("drill-enter-see-what-calls")
            }
            var c = card(center ? .center : .card, short, place, name: name, tip: tip, to: center ? .nowhere : .into(target(f)))
            c.key = "\(f.text("file")):\(int(f, "line"))\(how ?? "")"
            c.changed = f.text("changed") == "work" && !center
            c.working = f.text("changed") == "task"
            if how != nil {
                c.r.h += 18
                c.detail = handoff(f, compact: true)
            }
            return c
        }
        func folded(_ title: String, name: String, _ all: [JSON], how: String? = nil) -> Card {
            var c = card(.folded, title, name: name, tip: name)
            c.inside = all.map { f in
                var label = tr("drill-text-3", ["str": f.text("short"), "where": place(of: f)])
                var open = tr("drill-enter", ["str": f.text("short")])
                if let how {
                    let detail = handoff(f, compact: false)
                    label += " · \(detail)"
                    open += " · \(tr(how)) · \(detail)"
                }
                return Inside(label: label, name: open, target: target(f))
            }
            return c
        }
        mutating func join(_ a: Int, _ b: Int, _ dash: Dash = .solid) {
            let (a, b) = (s.cards[a].r, s.cards[b].r)
            s.lines.append(Line(from: Pt(a.right, a.mid.y), to: Pt(b.x, b.mid.y), dash: dash))
        }
        func count(_ layer: JSON) -> String {
            let n = list(layer, "functions").count
            return n == 0 ? tr("drill-no-functions-found") : tr("drill-worked-out-from-code", ["n": n])
        }

        /// Callers on the left, what they call to the right of them.
        mutating func graph(_ layer: JSON, left: Double) -> [Int] {
            let functions = list(layer, "functions"), n = functions.count
            let calls = list(layer, "calls").compactMap { c -> (Int, Int)? in
                guard let a = c[0].int, let b = c[1].int, (0..<n).contains(a), (0..<n).contains(b) else { return nil }
                return (a, b)
            }
            var next = [[Int]](repeating: [], count: n), called = [Bool](repeating: false, count: n)
            for (a, b) in calls {
                next[a].append(b)
                called[b] = true
            }
            var depth = [Int](repeating: 0, count: n), seen = [Int](repeating: 0, count: n)
            // An explicit stack: a long chain of calls must not use up the thread's own.
            func visit(_ start: Int) {
                var stack = [(start, 0, false)]
                while let (i, at, leaving) = stack.popLast() {
                    if leaving {
                        seen[i] = 2
                        continue
                    }
                    if seen[i] == 1 || at <= depth[i] && seen[i] == 2 { continue }
                    depth[i] = max(depth[i], at)
                    seen[i] = 1
                    stack.append((i, at, true))
                    stack += next[i].reversed().map { ($0, at + 1, false) }
                }
            }
            for i in 0..<n where !called[i] { visit(i) }
            for i in 0..<n where seen[i] == 0 { visit(i) }
            var rows = [Int](repeating: 0, count: (depth.max() ?? -1) + 1), placed: [Int] = []
            for (f, at) in zip(functions, depth) {
                placed.append(put(function(f), left + Double(at) * (cardW + gapX), pad + Double(rows[at]) * (cardH + gapY)))
                rows[at] += 1
            }
            for (a, b) in calls { join(placed[a], placed[b]) }
            return placed
        }

        mutating func step(_ layer: JSON) {
            let (prev, next) = d?.around([layer.text("id")]) ?? (nil, nil)
            var left = pad, from: Int?
            if let prev {
                let name = tr("drill-previous-step-enter", ["id": prev.id, "title": prev.title])
                from = put(card(.card, tr("drill-from", ["id": prev.id]), prev.title, name: name, to: .sibling(prev.id)), pad, pad)
                left += cardW + gapX
            }
            let placed = graph(layer, left: left)
            var y = placed.map { s.cards[$0].r.y }.max().map { $0 + cardH + gapY * 2 } ?? pad
            if let from, let first = placed.first { join(from, first) }
            if let next {
                let x = (placed.map { s.cards[$0].r.x }.max() ?? left) + cardW + gapX
                let name = tr("drill-next-step-enter", ["id": next.id, "title": next.title])
                let to = put(card(.card, tr("drill-text-4", ["id": next.id]), next.title, name: name, to: .sibling(next.id)), x, pad)
                if let last = placed.last { join(last, to) }
            }
            let files = list(layer, "files")
            for file in files {
                let path = file.text("file"), name = fileName(path), n = int(file, "functions")
                put(
                    card(
                        .card, name, tr("drill-whole-file", ["int": n]), name: tr("drill-file-enter", ["fileName": name, "int": n]), tip: path,
                        to: .into(["kind": "file", "file": JSON(path)])), left, y)
                y += cardH + gapY
            }
            for entry in list(layer, "entries") where entry.text("found") != "one" {
                let title = entry.text("name")
                if entry.text("found") == "none" {
                    put(
                        card(
                            .gone, title, tr("drill-function-can-t-be"), name: tr("drill-function-can-t-be-2", ["title": title]),
                            tip: entry.text("file")), left, y)
                } else {
                    let many = list(entry, "candidates")
                    put(
                        folded(
                            tr("drill-with-name", ["title": title, "count": many.count]),
                            name: tr("drill-functions-are-named-pick", ["title": title, "count": many.count]), many), left, y)
                }
                y += cardH + gapY
            }
            var parts: [String] = []
            if !placed.isEmpty { parts.append(tr("drill-text-5", ["count": placed.count])) }
            if !files.isEmpty { parts.append(tr("drill-text-6", ["files": files.count])) }
            s.summary =
                parts.isEmpty ? tr("drill-step-has-no-code") : parts.joined(separator: tr("kit-duty-sep")) + tr("drill-worked-out-from-code-2")
        }
        mutating func many(_ layer: JSON, rest: String) {
            _ = graph(layer, left: pad)
            s.summary = count(layer)
            let more = int(layer, "more")
            if more > 0 {
                s.summary += tr("drill-more-not-drawn", ["more": more])
                words(.hint, tr(rest, ["more": more]), pad, s.height)
            }
        }
        mutating func module(_ layer: JSON) {
            var y = pad, total = 0
            let uses = list(layer, "uses")
            for used in uses {
                words(.heading, "\(used.text("title")) · \(howShown(used.text("how")))", pad, y)
                y += headH
                let functions = list(used, "functions")
                if functions.isEmpty {
                    words(.hint, tr("drill-step-has-no-code-2"), pad, y)
                    y += headH
                    continue
                }
                var x = pad
                for f in functions {
                    if x + cardW > pad + 4 * (cardW + gapY) {
                        x = pad
                        y += cardH + gapY
                    }
                    put(function(f), x, y)
                    x += cardW + gapY
                    total += 1
                }
                y += cardH + gapY * 2
            }
            s.summary = total == 0 ? tr("drill-no-step-uses-yet") : tr("drill-used-by-worked-out", ["list": uses.count, "total": total])
        }

        mutating func around(_ layer: JSON) {
            let center = layer["function"], callers = layer["callers"], callees = layer["callees"]
            let x0 = pad, x1 = pad + cardW + gapX, x2 = pad + 2 * (cardW + gapX)
            let top = pad + headH + gapY
            func handed(_ side: String) -> Int { list(layer, side).count + list(layer, side + "Tests").count + int(layer, side + "More") }
            let from = handed("handedFrom"), to = handed("handsTo")

            var left: [Int] = [], right: [Int] = [], y = top
            for group in list(callers, "groups") {
                words(.heading, group.text("title"), x0, y)
                y += headH
                for f in list(group, "functions") {
                    left.append(put(function(f), x0, y))
                    y += cardH + gapY
                }
            }
            y = extras(callers, x0, y, verb: tr("drill-calls"))
            let (incoming, leftBottom) = handoffs(layer, "handedFrom", "drill-handed-from", x0, y)

            y = top + headH
            for f in list(callees, "groups").flatMap({ list($0, "functions") }) {
                right.append(put(function(f), x2, y))
                y += cardH + gapY
            }
            let common = list(callees, "common")
            if !common.isEmpty {
                let names = joined(common.prefix(2).map { $0.text("short") })
                let more = common.count > 2 ? tr("drill-more", ["count": common.count]) : ""
                put(
                    folded(
                        tr("drill-common", ["names": names, "common": more]),
                        name: tr("drill-called-from-many-places", ["count": common.count]), common), x2, y)
                y += cardH + gapY
            }
            y = extras(callees, x2, y, verb: tr("drill-calls-2"))
            let outside = int(callees, "outside")
            if outside > 0 {
                words(.hint, tr("drill-library-functions-or-code", ["outside": outside]), x2, y)
                y += headH
            }
            let (outgoing, rightBottom) = handoffs(layer, "handsTo", "drill-hands-to", x2, y == top + headH ? top : y)

            let cy = top + headH
            let me = put(function(center, center: true), x1, cy)
            func any(_ side: JSON, _ keys: String...) -> Bool { keys.contains { !list(side, $0).isEmpty } }
            words(
                .heading,
                tr(!left.isEmpty || any(callers, "tests", "maybe") ? "drill-who-calls" : from > 0 ? "drill-no-direct-caller" : "drill-nobody-found-calling"),
                x0, pad)
            words(
                .heading,
                tr(
                    !right.isEmpty || any(callees, "common", "maybe", "tests")
                        ? "drill-what-calls" : to > 0 ? "drill-no-direct-callee" : "drill-calls-no-function-in"), x2, pad)
            for (c, dash) in incoming { join(c, me, dash) }
            for (c, dash) in outgoing { join(me, c, dash) }
            for c in left { join(c, me) }
            for c in right { join(me, c) }

            var below = cy + cardH + gapY
            for id in center.strings("modules") {
                guard let name = d?.module(id)?.name else { continue }
                let said = tr("drill-enter-interface-see-functions", ["name": name])
                put(card(.link, tr("drill-uses", ["name": name]), name: said, tip: said, to: .module(id)), x1, below)
                below += 40
            }
            let unlinked = layer["unlinked"] == true
            if unlinked { words(.hint, tr("drill-function-has-no-recorded"), x1, below) }
            s.summary =
                unlinked
                ? tr("drill-code-only-no-calls")
                : tr(
                    "drill-called-from-calls-worked",
                    [
                        "callerCount": left.count + int(callers, "more") + list(callers, "tests").count,
                        "calleeCount": right.count + common.count + int(callees, "more"),
                    ])
            if from + to > 0 { s.summary += " · " + tr("drill-handoff-counts", ["from": from, "to": to]) }
            s.height = max(s.height, max(leftBottom, rightBottom) + pad)
        }
        private mutating func handoffs(_ layer: JSON, _ side: String, _ heading: String, _ x: Double, _ from: Double) -> ([(Int, Dash)], Double) {
            let direct = list(layer, side), tests = list(layer, side + "Tests"), more = int(layer, side + "More")
            var drawn: [(Int, Dash)] = [], at = from
            if direct.isEmpty, tests.isEmpty, more == 0 { return ([], at) }
            words(.hint, tr(heading), x, at)
            at += headH
            for f in direct {
                let c = function(f, how: heading)
                drawn.append((put(c, x, at), guess(f) ? .guess : .handoff))
                at += c.r.h + gapY
            }
            if !tests.isEmpty {
                let name = tr("drill-folded-open-pick-one", ["verb": tr(heading), "count": tests.count])
                put(folded(tr("drill-tests", ["count": tests.count]), name: name, tests, how: heading), x, at)
                at += foldH + gapY
            }
            if more > 0 {
                words(.hint, tr("drill-more-not-drawn-2", ["more": more]), x, at)
                at += headH
            }
            return (drawn, at)
        }
        private mutating func extras(_ side: JSON, _ x: Double, _ from: Double, verb: String) -> Double {
            var y = from
            let tests = list(side, "tests")
            if !tests.isEmpty {
                let name = tr("drill-folded-open-pick-one", ["verb": verb, "count": tests.count])
                put(folded(tr("drill-tests", ["count": tests.count]), name: name, tests), x, y)
                y += foldH + gapY
            }
            for maybe in list(side, "maybe") {
                let options = maybe.array ?? [], names = options.prefix(2).map { $0.text("short") }.joined(separator: tr("drill-or"))
                put(folded(tr("drill-maybe", ["names": names]), name: tr("drill-function-may-be-code", ["verb": verb, "names": names]), options), x, y)
                y += foldH + gapY
            }
            let more = int(side, "more")
            if more > 0 {
                words(.hint, tr("drill-more-not-drawn-2", ["more": more]), x, y)
                y += headH
            }
            return y
        }
    }

    public static func scene(_ layer: JSON, _ d: MapData?) -> Scene {
        var b = Build(d: d)
        switch layer.text("kind") {
        case "step": b.step(layer)
        case "stage": b.many(layer, rest: "drill-stage-has-not-drawn")
        case "file": b.many(layer, rest: "drill-file-has-not-drawn")
        case "module": b.module(layer)
        case "function": b.around(layer)
        default: break
        }
        var s = b.s
        func has(_ dash: Dash) -> Bool { s.lines.contains { $0.dash == dash } }
        var marks: [String] = []
        if has(.handoff) || has(.guess) {
            if has(.solid) { marks.append(tr("drill-direct-lines")) }
            if has(.handoff) { marks.append(tr("drill-handoff-lines")) }
            if has(.guess) { marks.append(tr("drill-type-lines")) }
            marks.append(tr("drill-unreviewed-links"))
        } else {
            marks.append(tr("drill-lines-are-calls-worked-2"))
        }
        if s.cards.contains(where: \.working) { marks.append(tr("drill-glow-agent-changing")) }
        if s.cards.contains(where: \.changed) { marks.append(tr("drill-green-frame-uncommitted-changes")) }
        let end = tr("group-drawn-end")
        s.legend = marks.joined(separator: end) + end
        s.width = max(200, s.width)
        s.height = max(200, s.height)
        return s
    }

    /// An interface as the background service is asked for it: with the steps that use it.
    public static func target(module id: String, _ d: MapData) -> JSON {
        let uses = d.users(of: id).map { ["step": JSON($0.step), "how": JSON($0.link.how), "at": JSON($0.link.at)] as JSON }
        return ["kind": "module", "id": JSON(id), "uses": JSON(uses)]
    }
    public static func target(_ id: String, _ d: MapData) -> JSON? {
        if id.hasPrefix("stage:") { return ["kind": "stage", "id": JSON(String(id.dropFirst(6)))] }
        if d.isStep(id) { return ["kind": "step", "id": JSON(id)] }
        return d.isModule(id) ? target(module: id, d) : nil
    }
    /// The function's own steps, or the step it was reached from.
    public static func steps(of f: JSON, path: [JSON], _ d: MapData) -> [String] {
        var steps = steps(f)
        if steps.isEmpty, let first = path.first, first.text("kind") == "step" { steps = [first.text("id")] }
        return steps.filter(d.isStep)
    }

    /// Who calls a function and what it calls, for a change order.
    private static func relations(_ layer: JSON) -> [String] {
        var out: [String] = []
        for (direct, transfers, label, transferLabel, noDirect, empty) in [
            ("callers", "handedFrom", "drill-who-calls", "drill-handed-from", "drill-no-direct-caller", "drill-nobody-found-calling"),
            ("callees", "handsTo", "drill-what-calls", "drill-hands-to", "drill-no-direct-callee", "drill-calls-no-function-in"),
        ] {
            let side = layer[direct]
            var handed = (list(layer, transfers) + list(layer, transfers + "Tests")).map { "\($0.text("short")) (\(handoff($0, compact: false)))" }
            if int(layer, transfers + "More") > 0 { handed.append(tr("drill-brief-more", ["more": int(layer, transfers + "More")])) }
            var seen = Set<String>()
            let names = (list(side, "groups").flatMap { list($0, "functions") } + list(side, "common") + list(side, "tests"))
                .map { $0.text("short") }.filter { seen.insert($0).inserted }
            var shown = Array(names.prefix(10))
            let more = names.count - shown.count + int(side, "more")
            if more > 0 { shown.append(tr("drill-brief-more", ["more": more])) }
            for maybe in list(side, "maybe") {
                let names = (maybe.array ?? []).map { $0.text("short") }.joined(separator: tr("drill-or"))
                shown.append(tr("drill-maybe", ["names": names]))
            }
            let outside = int(side, "outside")
            if direct == "callees", outside > 0 { shown.append(tr("drill-brief-outside-calls", ["outside": outside])) }
            if shown.isEmpty { shown.append(tr(handed.isEmpty ? empty : noDirect)) }
            out.append("【\(tr(label))】\(joined(shown))")
            if !handed.isEmpty { out.append("【\(tr(transferLabel))】\(joined(handed))") }
        }
        let unverified = int(layer["callEvidence"], "unverified")
        if unverified > 0 { out.append(tr("drill-unverified", ["count": unverified])) }
        // Marks that keep two directions apart on screen mean nothing in a copied order.
        let marks = CharacterSet(charactersIn: "\u{2066}\u{2067}\u{2068}\u{2069}\u{200E}\u{200F}")
        return out.map { $0.components(separatedBy: marks).joined() }
    }

    /// A change order for one function: the step's own order with the function in it, or one of its own when no step has it.
    public static func brief(_ layer: JSON, steps: [String], _ d: MapData, action: String, goals: [String], note: String) -> String? {
        let f = layer["function"]
        if f.isNull { return nil }
        let own = ["【\(tr("drill-brief-function"))】\(f.text("name"))（\(f.text("file")) \(lines(of: f))）"] + relations(layer)
        if steps.isEmpty {
            return """
                【改动位置】函数 \(f.text("short"))（\(d.project) 架构地图，不在地图的任何一步里）
                【动作】\(actionLine(action))
                【要改的】\(note.isBlank ? "（见下面我的说明）" : note.trimmed)

                """ + own.joined(separator: "\n") + Words.replyLine
        }
        var lines = d.brief(steps, action: action, goals: goals, note: note, howto: true).components(separatedBy: "\n")
        lines.insert(contentsOf: own, at: lines.dropFirst().firstIndex { $0.hasPrefix("【") } ?? lines.count)
        return lines.joined(separator: "\n")
    }
    public static func about(_ f: JSON) -> String {
        data(tr("drillin-about-function", ["str": f.text("short"), "str2": f.text("file"), "lines": lines(of: f)]))
    }
}
