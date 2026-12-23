// Changes to files, a page at a time, and the Markdown agents write.

import AppKit
import CoevonCore

@MainActor enum DiffView {
    private static func caption(_ runs: [Run]) -> Label {
        let l = Kit.hint("").selectable()
        l.set(runs)
        return l
    }
    /// Lines of code, those added and removed told apart by colour as well as by their first sign. Each run of them scrolls
    /// sideways on its own; the captions stay where they are.
    private static func code(_ lines: [(words: String, hue: Hue?)]) -> View {
        let l = Kit.code("")
        l.set(
            lines.enumerated().map { i, line in
                Run(
                    line.words + (i < lines.count - 1 ? "\n" : ""), mono: true, ink: line.hue.map { Tint($0) },
                    back: line.hue.map { Tint($0, 0.08) })
            })
        return Kit.scrollCode(l)
    }
    private static func draw(_ rows: ArraySlice<DiffRow>, into body: Stack) {
        body.clear()
        var lines: [(words: String, hue: Hue?)] = []
        func flush() {
            if !lines.isEmpty { body.add(code(lines)) }
            lines = []
        }
        for r in rows {
            switch r {
            case .added(let t): lines.append((t, .success))
            case .removed(let t): lines.append((t, .danger))
            case .plain(let t): lines.append((t, nil))
            case .file(let path, let note, let was):
                flush()
                body.add(caption([Run(path, bold: true, mono: true), Run(note), Run(was.map { tr("diff-was", ["line": $0]) } ?? "")]))
            case .caption(let words, let note):
                flush()
                body.add(caption([Run(words)] + (note.isEmpty ? [] : [Run(" · "), Run(note, mono: true)])))
            }
        }
        flush()
    }

    static func make(_ diff: String, truncated: Bool) -> Stack {
        let rows = DiffRow.rows(diff)
        let pages = max(1, (rows.count + DiffRow.page - 1) / DiffRow.page)
        var page = 0
        let body = col(2)
        let place = Kit.hint("")
        let previous = Kit.iconButton("chevron.left", tr("diff-previous-page-changes"))
        let next = Kit.iconButton("chevron.right", tr("diff-next-page-changes"))
        let turn = { [weak body, weak place, weak previous, weak next] (by: Int) in
            guard let body else { return }
            page = min(max(0, page + by), pages - 1)
            previous?.isSensitive = page > 0
            next?.isSensitive = page + 1 < pages
            place?.text = "\(page + 1) / \(pages)"
            draw(rows[min(page * DiffRow.page, rows.count)..<min((page + 1) * DiffRow.page, rows.count)], into: body)
        }
        previous.whenClicked { turn(-1) }
        next.whenClicked { turn(1) }
        turn(0)
        return col(
            8, row(4, previous, place, next).visible(pages > 1), Kit.scrollDown(body, 520),
            truncated ? Kit.hint(tr("diff-only-first-48-kib")) : nil)
    }
}

@MainActor enum MarkdownView {
    private static func text(_ spans: [Markdown.Span]) -> Label {
        let l = Kit.text("").selectable()
        l.set(
            spans.map { s in
                var r = Run(s.text)
                switch s.style {
                case .plain: break
                case .code: (r.mono, r.back) = (true, Tint(.text, 0.07))
                case .bold: r.bold = true
                case .italic: r.italic = true
                case .gone: r.gone = true
                case .link(let url): r.link = url
                }
                return r
            })
        // Where a link leads is shown before it opens, since an agent wrote it.
        l.onLink { url in
            go { if await app.confirm(tr("markdown-open-link-in-browser"), url, tr("tray-open")) { app.launch(url) } }
        }
        return l
    }
    static func code(_ words: String, _ language: String) -> Stack {
        let label = Kit.hint((1...24).contains(language.utf8.count) ? language : tr("details-code-2")).align(nil, .center)
        let copy = Kit.iconButton("doc.on.doc", tr("markdown-copy-code")) { app.copy(words, tr("markdown-code-copied")) }
        return Kit.inset(col(4, Kit.split(label, copy), Kit.scrollCode(Kit.code(words))))
    }
    private static func table(_ rows: [[[Markdown.Span]]]) -> Scroller {
        let g = Grid(16, 6)
        for (y, cells) in rows.enumerated() {
            for (x, cell) in cells.prefix(rows[0].count).enumerated() {
                let l = text(cell).most(chars: 40).align(nil, .start)
                l.set("heading", y == 0)
                g.attach(l, x, y)
            }
        }
        return Kit.scrollCode(g)
    }
    static func make(_ source: String) -> Stack {
        let b = col(8)
        for block in Markdown.blocks(source) {
            switch block {
            case .heading(let level, let t): b.add(text(t).wear(level <= 2 ? "title-4" : "heading"))
            case .text(let t): b.add(text(t))
            case .quote(let t): b.add(Kit.inset(text(t).wear("dim-label")))
            case .item(let depth, let mark, let t):
                let m = Kit.text(mark, "dim-label").align(nil, .start)
                m.least.width = 12
                let line = row(8, m, text(t).grow())
                line.margins.left = CGFloat(depth) * 16
                b.add(line)
            case .code(let language, let words): b.add(code(words, language))
            case .table(let rows): b.add(table(rows))
            case .rule: b.add(Separator())
            case .note(let words): b.add(Kit.hint(words))
            }
        }
        return b
    }
}
