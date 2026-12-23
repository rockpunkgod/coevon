// Finds the places a pasted error names. The text goes to the engine on this computer and nowhere else.

import CoevonCore

@MainActor enum GuideTrace {
    /// What the engine reads at once.
    private static let most = 256 * 1024

    private struct Place: Record {
        var file = ""
        var line = 0
        var state = ""
        var steps: [String] = []
        var moreSteps = false
        init() {}
        init(_ json: JSON) {
            file = json.at("file")
            line = json.at("line")
            state = json.at("state")
            steps = json.at("steps")
            moreSteps = json.at("more_steps")
        }
    }
    private struct Found: Record {
        var revision = ""
        var locations: [Place] = []
        var truncated = false
        var external = 0
        init() {}
        init(_ json: JSON) {
            revision = json.at("revision")
            locations = json.at("locations")
            truncated = json.at("truncated")
            external = json.at("external")
        }
    }

    static func view(_ d: MapData, over: Dialog?, back: @escaping () -> Void) -> View {
        let input = Area(placeholder: tr("guide-trace-paste"), least: 102, most: 220)
        input.view.call(tr("guide-trace-paste"))
        let results = col(8)
        var isClosed = false
        over?.onClosed { isClosed = true }
        let find = Kit.slow(.primary, "magnifyingglass", tr("guide-trace-find")) { [weak input, weak results, weak over] in
            guard let words = input?.text else { return false }
            input?.view.isEditable = false
            let read = await look(d, words)
            input?.view.isEditable = true
            guard let input, let results, !isClosed else { return false }
            switch read {
            case .success(let found):
                input.text = ""
                results.clear()
                fill(results, d, found, over)
                return true
            case .failure(let e):
                results.clear()
                results.add(Kit.tone(e.tone, e.words))
                return false
            }
        }
        find.isSensitive = false
        input.onChange { [weak input, weak find, weak results] in
            find?.isSensitive = input?.trimmed.isEmpty == false
            results?.clear()
        }
        return col(
            10, Kit.strong(tr("guide-trace-open")), Kit.hint(tr("guide-trace-local")), input,
            wrap(find, Kit.ghost("chevron.left", tr("guide-trace-back"), back)), results)
    }
    private struct Miss: Error { var tone, words: String }
    private static func look(_ d: MapData, _ words: String) async -> Result<Found, Miss> {
        func miss(_ id: String, _ tone: String = "warn") -> Result<Found, Miss> { .failure(Miss(tone: tone, words: tr(id))) }
        if words.utf8.count > most { return miss("guide-trace-long") }
        guard let raw = try? await Engine.run(d.path, ["--repo", d.repo, "locate-error"], input: words), let json = JSON(parsing: raw)
        else { return miss("guide-unavailable") }
        let read = Found(json)
        if read.revision != d.doc.revision || app.data !== d { return miss("guide-stale") }
        return read.locations.isEmpty ? miss("guide-trace-empty", "") : .success(read)
    }
    private static func fill(_ b: Stack, _ d: MapData, _ found: Found, _ over: Dialog?) {
        b.add(Kit.hint(tr("guide-trace-note")))
        let frames = found.locations.map { "File \"\($0.file)\", line \($0.line)" }.joined(separator: "\n")
        let words = "\(tr("signals-title")) · \(tr("signals-noise")) \(found.external)"
        b.add(Kit.ghost("chevron.right", words) { SignalsPanel.find(frames) }.align(.start))
        if found.truncated { b.add(Kit.tone("warn", tr("guide-trace-limited"))) }
        for at in found.locations {
            let path = "\(at.file) · \(at.line)"
            guard at.state == "found" else {
                let why = tr(at.state == "outOfRange" ? "guide-trace-range" : "guide-trace-unavailable")
                b.add(col(2, Kit.strong(path), Kit.tone("warn", why)))
                continue
            }
            let names = at.steps.map { id in d.title(id) == id ? id : "\(d.title(id)) (\(id))" }
            let steps = "\(tr("guide-trace-steps")) · \(joined(names))\(at.moreSteps ? "…" : "")"
            b.add(col(
                2, GuideEvidence.place(path, at.file, at.line, over: over),
                names.isEmpty ? nil : GuideCard.short(Kit.hint(steps), steps)))
        }
    }
}
