import Foundation

extension GuideRoute {
    public var label: String { method.isEmpty ? path : "\(method) \(path)" }
}
extension GuideCheck {
    public var isTranslation: Bool { at.file.lowercased().hasSuffix(".ftl") }
    public func matches(_ query: String) -> Bool {
        let q = query.lowercased()
        if q.isEmpty { return true }
        let sites = [receiver, schema, handler].compactMap { $0 } + candidates
        var said = [subject, caller ?? "", at.file]
        said += sites.map(\.file)
        said += missing + extra + methods
        said += types.map(\.field)
        return said.contains { $0.lowercased().contains(q) }
    }
}
extension GuideGroup {
    public var automatic: Bool { id.hasPrefix("file:") }
    public var page: String { routes.first { $0.kind == "page" }?.path ?? "" }
    public var isAPI: Bool { routes.contains { $0.kind == "api" } }
    public var title: String {
        if id.hasPrefix("module:") { return name }
        let topic = topic.isEmpty ? name : tr("guide-topic-\(topic)")
        if automatic, !page.isEmpty { return tr("guide-page-name", ["name": topic]) }
        if automatic, isAPI { return tr("guide-api-name", ["name": topic]) }
        return topic.isEmpty || name.lowercased().contains(topic.lowercased()) ? name : topic
    }
    /// Where looking inside starts.
    public var drill: String { id.hasPrefix("stage:") ? id : ids.first ?? "" }
}

/// The feature map: groups of pages, requests and files the engine found, and which of them may change together. The projection
/// is disposable: the background service works out the selection again before it shows a review.
public final class Guide {
    public struct Scope {
        public var files: [String] = []
        public var shared: [String] = []
        public var lockedBy: [Int] = []
        public var blocked = Set<Int>()
    }
    public let doc: GuideDoc
    private var outgoing: [Int: [GuideLink]] = [:]
    private var incoming: [Int: [GuideLink]] = [:]
    private var names: (language: String, all: [String]) = ("", [])

    public init(_ source: GuideDoc) {
        var doc = source
        let known = doc.groups.indices
        doc.links = doc.links.filter { known.contains($0.from) && known.contains($0.to) }
        for i in known {
            doc.groups[i].shared = doc.groups[i].shared.filter(known.contains)
            doc.groups[i].affected = doc.groups[i].affected.filter(known.contains)
        }
        // Keep page → action → request together, ahead of leaf elements. No ranking ever adds a link or changes which files can
        // be selected.
        let asks = Set(doc.links.filter { ["http", "message", "call"].contains($0.kind) }.map(\.from))
        func first(_ e: GuideLink) -> Bool {
            ["http", "message"].contains(e.kind) || ["component", "call"].contains(e.kind) && asks.contains(e.to)
        }
        let kept = doc.links.filter { $0.from != $0.to && $0.kind != "reexport" }
        for e in kept { incoming[e.to, default: []].append(e) }
        for e in kept.filter(first) + kept.filter({ !first($0) }) { outgoing[e.from, default: []].append(e) }
        self.doc = doc
    }

    public func next(_ i: Int) -> [Int] {
        var out: [Int] = []
        for e in outgoing[i] ?? [] where !out.contains(e.to) { out.append(e.to) }
        return out
    }

    /// Follows actual dependencies, keeping branches, cycles and unconnected groups visible once each. A gap between neighbours
    /// always means no arrow.
    public func diagram(_ visible: Set<Int>) -> [Int] {
        func order(_ i: Int) -> (Int, Int, Int) {
            ((incoming[i] ?? []).contains { visible.contains($0.from) } ? 1 : 0, doc.groups[i].page.isEmpty ? 1 : 0, i)
        }
        var left = visible, out: [Int] = []
        for start in visible.sorted(by: { order($0) < order($1) }) {
            var at: Int? = start
            while let i = at, left.remove(i) != nil {
                out.append(i)
                at = next(i).first(where: left.contains)
            }
        }
        return out
    }

    public func description(_ i: Int, among context: Set<Int>? = nil) -> String {
        func seen(_ j: Int) -> Bool { context?.contains(j) ?? true }
        if let e = (outgoing[i] ?? []).first(where: { ["component", "http", "message"].contains($0.kind) && seen($0.to) }) {
            return tr(e.kind == "component" ? "guide-shows" : "guide-requests", ["names": name(e.to)])
        }
        if let e = (incoming[i] ?? []).first(where: { ["http", "message"].contains($0.kind) && seen($0.from) }) {
            return tr("guide-handles", ["names": name(e.from)])
        }
        let others = doc.groups[i].affected.filter(seen).prefix(2).map(name)
        return others.isEmpty ? doc.groups[i].page : tr("guide-affects", ["names": joined(others)])
    }

    /// A shared file stays locked until every group using it is selected.
    public func scope(_ chosen: Set<Int>) -> Scope {
        let groups = doc.groups, order = chosen.sorted()
        var s = Scope()
        for j in order.flatMap({ groups[$0].shared }) where !chosen.contains(j) && !s.lockedBy.contains(j) { s.lockedBy.append(j) }
        let exclude = Set(s.lockedBy.flatMap { groups[$0].files })
        let files = Set(order.flatMap { groups[$0].files }).sorted()
        s.files = files.filter { !exclude.contains($0) }
        s.shared = files.filter(exclude.contains)
        s.blocked = chosen.filter { groups[$0].files.allSatisfy(exclude.contains) }
        return s
    }

    /// Two different permissions must never appear to have the same name: the page or request tells them apart, then the file.
    public func name(_ i: Int) -> String {
        if names.language != Words.current {
            var all = doc.groups.map(\.title)
            func twice() -> [Int] {
                let count = Dictionary(all.map { ($0.lowercased(), 1) }, uniquingKeysWith: +)
                return all.indices.filter { count[all[$0].lowercased()]! > 1 }
            }
            for i in twice() {
                let g = doc.groups[i]
                let label =
                    g.routes.first { ["page", "api"].contains($0.kind) }?.label
                    ?? (g.automatic && g.name == all[i] ? g.readOnlyFile ?? g.files.first ?? "" : g.name)
                if !label.isEmpty, label != all[i] { all[i] += " · \(label)" }
            }
            for i in twice() { all[i] += " · \(doc.groups[i].id)" }
            names = (Words.current, all)
        }
        return names.all[i]
    }

    public func affected(_ chosen: Set<Int>) -> [Int] {
        let all = Set(chosen.flatMap { doc.groups[$0].affected }).subtracting(chosen).sorted()
        return all.filter { !doc.groups[$0].page.isEmpty } + all.filter { doc.groups[$0].page.isEmpty }
    }
}
