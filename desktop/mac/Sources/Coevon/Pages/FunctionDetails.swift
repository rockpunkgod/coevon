// One function, while the map is opened down to it.

import CoevonCore

@MainActor enum FunctionDetails {
    static func make(_ d: MapData, _ layer: JSON) -> View {
        let f = layer["function"]
        let (file, line, end, name) = (f.text("file"), f["line"].int ?? 0, f["endLine"].int ?? 0, f.text("short"))
        let sub = end > line
            ? tr("details-lines", ["file": file, "line": line, "end": end]) : tr("details-line", ["file": file, "line": line])
        let steps = f.strings("steps").filter { !$0.isEmpty }.map { id in
            Kit.ghost("arrow.up", "\(id) \(d.title(id))") {
                app.select([id])
                app.reveal(id, on: "graph")
            }.tipped(tr("details-back-map-with-selected", ["id": id]))
        }
        let changed = ["task": ("accent", "details-agent-changing-function"), "work": ("success", "details-function-has-changes-not")]
        let drill = app.pages.graph.drill
        let ask = Kit.slow(.primary, "bubble.left", tr("details-ask")) {
            await drill.ask(about: f)
            return true
        }
        return col(
            14, DetailsPane.header(tr("details-functions"), "plain", name, sub),
            steps.isEmpty ? Kit.hint(tr("details-function-isn-t-in")) : col(4, Kit.hint(tr("details-belongs")), wrap(steps)),
            changed[f.text("changed")].map { Kit.tone($0.0, tr($0.1)) },
            wrap(
                ask.tipped(tr("details-ask-about-function-step")),
                Kit.secondary("doc.on.doc", tr("details-copy-change-order")) { drill.copyBrief(layer) }
                    .tipped(tr("details-copy-change-order-for")),
                Kit.secondary("plus", tr("details-add-do")) { drill.addToTodo(f) }.tipped(tr("details-add-do-list-under")),
                Kit.ghost("arrow.up.forward.square", tr("details-open-in-vs-code")) { app.openCode(at: file, line: line) }),
            evidence(layer["callEvidence"]), source(layer["source"], name))
    }

    /// The calls that nobody could confirm, and where to look.
    private static func evidence(_ checks: JSON) -> View? {
        let (total, pending) = (checks["total"].int ?? 0, checks["unverified"].int ?? 0)
        if total == 0 { return nil }
        let title = tr("drill-evidence", ["count": total])
        let fold = Kit.disclosure(title) {
            let all = checks["entries"].array ?? []
            return col(12, all.map(entry), total > all.count ? Kit.hint(tr("drill-brief-more", ["more": total - all.count])) : nil)
        }
        if pending > 0 { fold.head = col(2, Kit.strong(title), Kit.hint(tr("drill-unverified", ["count": pending]))) }
        return fold.called(title)
    }
    private static func entry(_ e: JSON) -> View {
        let (from, to, site) = (e["from"], e["to"], e["line"].int ?? 0)
        let reasons = [
            "cross_language": "drill-cross-language", "rust_macro": "drill-rust-macro", "rust_method": "drill-rust-method",
        ]
        func place(_ label: String, _ path: String, _ at: Int) -> View? {
            if path.isEmpty || at <= 0 { return nil }
            return Kit.link("\(tr(label)) · \(path) · \(at)") { app.openCode(at: path, line: at) }
        }
        return col(
            3, Kit.strong("\(from.text("name"))\(e.text("via") == "rust_module" ? " → " : " · ")\(to.text("name"))"),
            Kit.hint(tr(reasons[e.text("reason")] ?? "drill-rust-module")),
            site > 0
                ? place("drill-call-site", from.text("file"), site) : place("drill-definition", from.text("file"), from["line"].int ?? 0),
            place("drill-definition", to.text("file"), to["line"].int ?? 0))
    }
    private static func source(_ source: JSON, _ name: String) -> View? {
        guard let lines = source["lines"].array else { return nil }
        let first = source["first"].int ?? 0
        let numbered = lines.enumerated().map { i, l in
            let n = String(first + i)
            return String(repeating: " ", count: max(0, 5 - n.count)) + n + "  " + l.word
        }
        let code = Kit.code(numbered.joined(separator: "\n")).selectable().align(.start).called(tr("details-code", ["str": name]))
        return col(
            8, Kit.hint(tr("details-code-2")), Kit.inset(Kit.scrollCode(code)),
            source["cut"] == true ? Kit.hint(tr("details-only-first-200-lines")) : nil
        ).margin(2, 0, 0)
    }
}
