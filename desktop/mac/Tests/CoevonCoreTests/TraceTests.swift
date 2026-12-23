import Foundation
import XCTest

@testable import CoevonCore

/// The Linux window has the same map, words and drawing in Rust, and `desktop/core/examples/trace.rs` writes down everything it
/// makes of a map. This makes the same of it here and compares line by line. `COEVON_TRACE` names what that program wrote.
final class TraceTests: XCTestCase {
    static let root = URL(fileURLWithPath: #filePath).appendingPathComponent("../../../../..").standardizedFileURL
    private var lines: [String] = []

    override func setUp() { Words.folder = Self.root.appendingPathComponent("assets/i18n") }

    func testTheWindowSaysAndDrawsWhatTheOneForLinuxDoes() throws {
        let env = ProcessInfo.processInfo.environment
        guard let file = env["COEVON_TRACE"] else { throw XCTSkip("COEVON_TRACE names nothing to compare with") }
        let x = try XCTUnwrap(readJSON(Self.root.appendingPathComponent("desktop/core/tests/trace.json").path))
        write(x)
        if let export = env["COEVON_TRACE_MAP"] { map("map", MapDoc(try XCTUnwrap(readJSON(export))), x) }
        let wanted = try String(contentsOfFile: file, encoding: .utf8).split(separator: "\n", omittingEmptySubsequences: false).dropLast()
        var wrong = 0
        for (i, (a, b)) in zip(lines, wanted).enumerated() where !a.unicodeScalars.elementsEqual(b.unicodeScalars) {
            wrong += 1
            if wrong < 40 { XCTFail("line \(i + 1)\n  here: \(a)\n  there: \(b)") }
        }
        XCTAssertEqual(lines.count, wanted.count)
        XCTAssertEqual(wrong, 0)
        if let keep = env["COEVON_TRACE_OUT"] { try lines.joined(separator: "\n").write(toFile: keep, atomically: true, encoding: .utf8) }
    }

    private func out(_ name: String, _ words: String) {
        lines.append(name + "\t" + Words.macKeys(words).replacingOccurrences(of: "\\", with: "\\\\").replacingOccurrences(of: "\n", with: "\\n"))
    }
    private func draw(_ name: String, _ g: Graph) {
        let pen = Pen()
        g.draw(pen)
        if g.look.matches != nil { pen.said.sort { $0.utf8.lexicographicallyPrecedes($1.utf8) } }
        pen.said.forEach { out(name, $0) }
        out(name, n(g.legendHeight))
    }

    private func sentences() {
        for (code, _) in Words.languages {
            Words.set(code)
            let text = try! String(contentsOf: Words.folder.appendingPathComponent("\(code).ftl"), encoding: .utf8)
            let all = text.components(separatedBy: "\n")
            for (i, line) in all.enumerated() {
                guard let eq = line.range(of: " ="), !line.hasPrefix(" "), !line.hasPrefix("#") else { continue }
                let id = String(line[..<eq.lowerBound])
                // Said for the system the program runs on.
                if ["menu-reveal", "tasks-open-in-file-explorer"].contains(id) { continue }
                let body = all[i...].prefix { !$0.isEmpty }.joined(separator: "\n")
                let names = Set(body.components(separatedBy: "$").dropFirst().map { String($0.prefix { $0.isLetter || $0.isNumber || $0 == "_" || $0 == "-" }) })
                for k in names.isEmpty ? [0] : [0, 1, 2, 3, 11, 21, 100, 1_000_000] {
                    out("say \(code) \(id) \(k)", Words.say(id, names.map { (key: $0, value: k as any Filling) }))
                }
            }
            for s in [0, 59, 3600, 7325] { out("span", span(s)) }
            for b in [0, 1023, 1536, 5 << 20] { out("size", size(b)) }
            out("reply", Words.replyLine)
            out("joined", joined(["a", "b"]))
            out("data", data("x"))
        }
    }

    private func map(_ name: String, _ doc: MapDoc, _ x: JSON) {
        let d = MapData(doc, path: "/tmp/shop/docs/arch-map.json")
        let ids = d.nodes.map(\.id) + d.modules.map(\.id)
        out("project", "\(d.project) \(d.repo) \(d.root)")
        func some(_ s: String?) -> String { s.map { "Some(\"\($0)\")" } ?? "None" }
        for id in ids {
            let (a, b) = d.around([id])
            out(id, "\(d.title(id)) \(some(a?.id)) \(some(b?.id)) \(d.rank(of: id))")
            out(id, d.brief([id], action: "change", goals: [], note: "", howto: true))
        }
        let picks = [Array(ids.prefix(2)), stride(from: ids.count - 1, through: 0, by: -2).map { ids[$0] }, ids]
        for (k, pick) in picks.enumerated() {
            out("label", d.label(pick))
            out("brief", d.brief(pick, action: actionKinds[k].key, goals: [goalKinds[k].word], note: " do it \n", howto: k == 1))
            for up in [false, true] { out("reach", d.sorted(d.reach(pick, up: up).keys).joined(separator: " ")) }
            out("team", d.teamLine(pick))
            out("files", d.scopeFiles(pick).joined(separator: " "))
        }
        out(
            "basket",
            d.text(basket: [Basket(ids: picks[0], action: "ask"), Basket(note: "n", difference: ProposalItem(key: "k", op: "retire"))]))
        for q in x.strings("search") { out("search", d.sorted(d.search(q)).joined(separator: " ")) }
        let l = Layout(d)
        out("bounds", r(l.bounds))
        l.stages.forEach { out("stage", "\($0.id) \(r($0.r))") }
        l.mods.forEach { out("module", "\($0.id) \($0.short) \(r($0.r))") }
        for x in l.flow + l.uses {
            out("route", "\(x.source) \(x.target) \(x.label) \(x.how) \(x.pts.map(p).joined(separator: " ")) \(p(x.labelAt))")
        }

        let g = Graph()
        g.look.motion = false
        g.setData(d, keepView: false)
        g.resize(1200, 800)
        _ = g.tick(1)
        draw("\(name) plain", g)
        g.look.sel = [ids[0]]
        g.look.focus = ids[0]
        g.look.keyboard = true
        g.look.allEdges = true
        g.look.palette = Palette(dark: true, accent: Ink(0x60CDFF), accentText: Ink(0x9AD8FF))
        g.look.trace = "down"
        g.look.traced = d.reach([ids[0]], up: false)
        g.look.highlight = Set(g.look.traced.keys).union([ids[0]])
        g.look.changed = Set(stride(from: 0, to: ids.count, by: 3).map { ids[$0] })
        g.look.unreviewed = Set(d.stages.prefix(1).map(\.id))
        g.sync()
        _ = g.tick(2)
        for zoom in [0.3, 0.7, 1, 1.7] {
            g.zoom(by: zoom / g.zoom, at: Pt(300, 200), 2, 0)
            draw("\(name) traced \(zoom == 1 ? "1" : "\(zoom)")", g)
        }
        var at = ids[0]
        let keys: [(Graph.Key, String)] = [
            (.down, "Down"), (.right, "Right"), (.down, "Down"), (.down, "Down"), (.down, "Down"), (.down, "Down"), (.down, "Down"),
            (.right, "Right"), (.left, "Left"), (.up, "Up"), (.up, "Up"), (.left, "Left"),
        ]
        for (key, word) in keys {
            g.look.focus = at
            if case .focus(let id) = g.key(key, shift: false, command: true, 3) { at = id }
            out("key", "\(word) \(at)")
        }

        d.overlay = ActivitySnapshot(x["activity"])
        nameTasks(TasksState(x["tasks"]))
        let all = RequirementsState(x["requirements"])
        for (id, s) in all.steps { out("requirement", "\(id) \(requirementHint(s, all))") }
        g.look.requirements = all
        g.look.highlight = nil
        g.look.trace = ""
        g.look.traced = [:]
        for filter in [nil, Activity.main, "t1", "t2"] as [String?] {
            Activity.filter(filter)
            g.readActivity()
            _ = g.tick(4)
            g.fit(4)
            for zoom in [0.5, 1, 1.6] {
                g.zoom(by: zoom / g.zoom, at: Pt(0, 0), 4, 0)
                draw("\(name) \(some(filter)) \(zoom == 1 ? "1" : "\(zoom)")", g)
            }
            for y in stride(from: 0.0, to: 800, by: 23) {
                for x in [40.0, 160, 330, 420, 640] where g.pointerMoved(Pt(x, y)).changed { out("hint", g.hint ?? "") }
            }
        }
        Activity.filter(nil)
        Activity.mark(Dictionary(uniqueKeysWithValues: zip(ids.prefix(3), [.done, .planned, .extra])))
        g.readActivity()
        _ = g.tick(5)
        draw("\(name) marks", g)
        Activity.mark(nil)
        for (e, _) in Activity.proposals(d, all: true) {
            Activity.validate(d, e.items).forEach { out("problem", $0) }
            out("related", e.related([]).joined(separator: " "))
            for i in e.items { out("item", "\(i.summary) \(i.detail) \(i.needsJSON) \(i.json)") }
        }
        for x in ["db", ids[0]] {
            Activity.evidence(d, module: x).forEach { out("evidence", $0.event.id) }
            Activity.decisions(d, step: x).forEach { out("decision", "\($0.question) \($0.at)") }
        }
        var s = SignalOverlay(SignalReport(x["signals"]))
        let targets = [Int](x["targets"])
        for step in 0..<3 {
            if step == 1 { s.attach(ProbeRun(x["probe"]), targets: targets) }
            if step == 2 { s.attach(BoundaryRun(x["boundary"]), targets: targets) }
            d.signals = s
            g.look.matches = []
            for zoom in [0.5, 1.2] {
                g.zoom(by: zoom / g.zoom, at: Pt(0, 0), 6, 0)
                draw("\(name) signals \(step) \(zoom)", g)
            }
        }
        for x in x["layers"].array ?? [] {
            let s = Drill.scene(x, d)
            out("scene", "\(n(s.width)) \(n(s.height)) \(s.summary) \(s.legend)")
            for k in s.cards {
                out("card", "\(k.key) \(r(k.r)) \(k.title)|\(k.sub)|\(k.detail)|\(k.tip)|\(k.name) \(k.changed) \(k.working)")
                k.inside.forEach { out("inside", "\($0.label)|\($0.name)|\($0.target)") }
            }
            s.lines.forEach { out("line", "\(p($0.from)) \(p($0.to)) \($0.dash)") }
            for steps in [Drill.steps(of: x["function"], path: [["kind": "step", "id": JSON(ids[0])]], d), []] {
                out("order", Drill.brief(x, steps: steps, d, action: "ask", goals: [], note: "why") ?? "")
            }
        }
    }

    private func write(_ x: JSON) {
        sentences()
        for code in ["zh-CN", "ar", "en"] {
            Words.set(code)
            out("language", code)
            for how in howKinds { out("how", howShown(how.word)) }
            out("goal", goalShown("更快"))
            map("fixture", MapDoc(x["map"]), x)
            let run = BoundaryRun(x["boundary"])
            out("boundary", "\(run.summary) \(run.source)")
            for k in run.cases { out("case", "\(k.badge) \(k.basisText) \(k.details)") }
            for s in ProbeRun(x["probe"]).samples { out("sample", "\(s.badge) \(s.display)") }
            let (before, rounds) = Team.rounds(x["team"], brief: "make it")
            out("before", before.joined(separator: "|"))
            for k in rounds {
                let parts = k.parts.map { "\($0.label)=\($0.words)" }.joined(separator: "|"), usage = k.usage.map { "\($0.short)/\($0.text)" } ?? ""
                out("round", "\(k.number) \(k.title) \(k.active) \(parts) \(usage) \(k.rejected ?? "") \(k.warnings.joined(separator: "|"))")
            }
            x.strings("safe").forEach { out("safe", Team.safe($0)) }
            for m in x["team"]["members"].array ?? [] { out("member", "\(Team.name(m)) \(Team.role(m)) \(Team.model(m))") }
            func spans(_ s: [Markdown.Span]) -> String {
                s.map { s in
                    if case .link(let u) = s.style { return "[link \(u):\(s.text)]" }
                    return "[\(s.style):\(s.text)]"
                }.joined()
            }
            for m in x.strings("markdown") {
                for b in Markdown.blocks(m) {
                    switch b {
                    case .heading(let l, let s): out("block", "heading \(l) \(spans(s))")
                    case .text(let s): out("block", "text \(spans(s))")
                    case .quote(let s): out("block", "quote \(spans(s))")
                    case .item(let depth, let mark, let text): out("block", "item \(depth) \(mark) \(spans(text))")
                    case .code(let language, let text): out("block", "code \(language) \(text)")
                    case .table(let rows): out("block", rows.map { $0.map(spans).joined(separator: "|") }.joined(separator: "\n"))
                    case .rule: out("block", "rule")
                    case .note(let s): out("block", "note \(s)")
                    }
                }
            }
            for t in x.strings("diff") {
                for row in DiffRow.rows(t) {
                    switch row {
                    case .file(let path, let note, let was): out("diff", "file \(path) \(note) \(was ?? "")")
                    case .caption(let a, let b): out("diff", "caption \(a) \(b)")
                    case .added(let l): out("diff", "added \(l)")
                    case .removed(let l): out("diff", "removed \(l)")
                    case .plain(let l): out("diff", "plain \(l)")
                    }
                }
            }
            let g = Guide(GuideDoc(x["guide"]))
            for i in g.doc.groups.indices { out("group", "\(g.name(i)) | \(g.description(i)) | \(g.next(i)) | \(g.doc.groups[i].drill)") }
            for pick in [[0], [0, 1], [4, 5], [2, 3]] as [Set<Int>] {
                let s = g.scope(pick)
                out(
                    "scope",
                    "\(s.files.joined(separator: " ")) | \(s.shared.joined(separator: " ")) | \(s.lockedBy) | \(s.blocked.sorted()) | \(g.affected(pick))")
                out("diagram", "\(g.diagram(pick.union([1, 0])))")
            }
            for k in (x["checks"].array ?? []).map(GuideCheck.init) {
                out("check", "\(k.isTranslation) \(["foo", "BAR", "r.PY", "zz", ""].map(k.matches))")
            }
            for t in x.strings("times") {
                let at = moment(t)
                out("time", "\(at ?? -1) \(at.map { "\(when($0)) \(clock($0))" } ?? "")")
            }
        }
        for a in x["commands"].array ?? [] {
            let c = Command("p", [String](a), timeout: 5)
            out("command", "\(c.argsLine) \(c.secret) \(c.json)")
        }
        for l in x.strings("lines") { out("split", Command.split(l)?.joined(separator: "|") ?? "-") }
        Words.set("en")
    }
}

private func n(_ v: Double) -> String {
    let s = String(format: "%.2f", v)
    return s == "-0.00" ? "0.00" : s
}
private func r(_ r: Box) -> String { [r.x, r.y, r.w, r.h].map(n).joined(separator: ",") }
private func p(_ p: Pt) -> String { "\(n(p.x)),\(n(p.y))" }
private func c(_ c: Ink) -> String { String(format: "%02x%02x%02x%02x", c.r, c.g, c.b, c.a) }

/// Stands in for the window's graphics: every character is as wide as its font is large, times 0.6.
private final class Pen: Painter {
    var said: [String] = []
    func fillRound(_ b: Box, _ radius: Double, _ k: Ink) { said.append("fill \(r(b)) \(n(radius)) \(c(k))") }
    func strokeRound(_ b: Box, _ radius: Double, _ k: Ink, _ w: Double, dash: Bool) {
        said.append("stroke \(r(b)) \(n(radius)) \(c(k)) \(n(w)) \(dash)")
    }
    func fillCircle(_ at: Pt, _ radius: Double, _ k: Ink) { said.append("dot \(p(at)) \(n(radius)) \(c(k))") }
    func strokeCircle(_ at: Pt, _ radius: Double, _ k: Ink, _ w: Double) { said.append("ring \(p(at)) \(n(radius)) \(c(k)) \(n(w))") }
    func path(_ points: [Pt], _ radius: Double, _ k: Ink, _ w: Double, dash: Bool) {
        said.append("path \(points.map(p).joined(separator: " ")) \(n(radius)) \(c(k)) \(n(w)) \(dash)")
    }
    func polygon(_ points: [Pt], _ k: Ink) { said.append("polygon \(points.map(p).joined(separator: " ")) \(c(k))") }
    func text(_ words: String, _ b: Box, _ k: Ink, _ t: Type) {
        said.append("text \(words) \(r(b)) \(c(k)) \(n(t.size))/\(t.weight)\(t.center ? "c" : "")\(t.wrap ? "w" : "")")
    }
    func icon(_ icon: Icon, _ b: Box, _ size: Double, _ k: Ink) { said.append("icon \(icon) \(r(b)) \(n(size)) \(c(k))") }
    func width(_ words: String, _ t: Type) -> Double { Double(words.unicodeScalars.count) * t.size * 0.6 }
    func wrapped(_ words: String, _ t: Type, _ width: Double) -> (w: Double, h: Double) {
        let full = self.width(words, t)
        return (min(full, width), max(1, (full / width).rounded(.up)) * t.size * 1.4)
    }
    func dots(_ b: Box, from: Pt, step: Double, radius: Double, _ k: Ink) { said.append("dots \(r(b)) \(p(from)) \(n(step)) \(n(radius)) \(c(k))") }
}
