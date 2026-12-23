import Foundation

public enum Agents {
    public static let all = ["codex", "gemini", "claude"]

    public static func normalize(_ agent: String) -> String {
        let id = agent.trimmingCharacters(in: .whitespaces).lowercased()
        switch id {
        case "claude", "claude code", "claude-code": return "claude"
        case "gemini", "agy", "antigravity": return "gemini"
        default: return id
        }
    }
    public static func known(_ agent: String) -> Bool { all.contains(normalize(agent)) }
    public static func name(_ agent: String, _ fallback: String = "") -> String {
        switch normalize(agent) {
        case "claude": "Claude Code"
        case "gemini": "Gemini"
        case "codex": "Codex"
        default: fallback.isBlank ? agent : fallback
        }
    }
    public static func serviceNotice(_ agent: String, model: String) -> String {
        let end = model.isBlank ? tr("group-drawn-end") : tr("mapdata-model", ["modelText": model])
        return switch normalize(agent) {
        case "claude": tr("mapdata-claude-code-sends-list") + end
        case "gemini": tr("mapdata-gemini-agy-sends-list") + end
        case "codex": tr("mapdata-codex-sends-list-project") + end
        default: tr("mapdata-runs-list", ["displayName": name(agent)]) + end
        }
    }
    public static func proposalNotice(_ agent: String) -> String {
        switch normalize(agent) {
        case "claude": tr("mapdata-claude-code-sends-plan")
        case "gemini": tr("mapdata-gemini-agy-sends-plan")
        case "codex": tr("mapdata-codex-sends-plan-project")
        default: tr("mapdata-carries-out-plan", ["displayName": name(agent)])
        }
    }
}

extension String {
    public var isBlank: Bool { allSatisfy(\.isWhitespace) }
    public var trimmed: String { trimmingCharacters(in: .whitespacesAndNewlines) }
}

extension Role {
    public var title: String {
        tr("mapdata-text", ["label": label, "agentName": agentName.isBlank ? Agents.name(agent) : agentName])
    }
    public func with(agent other: String) -> Role {
        var r = self
        r.agent = Agents.normalize(other.isBlank ? agent : other)
        r.agentName = Agents.name(r.agent, agentName)
        return r
    }
}

/// A way to change the selection. The lines are the change order's own words (an order is written for an agent and stays in
/// Chinese); the person sees `action-<key>`.
public let actionKinds: [(key: String, line: String)] = [
    ("optimize", "优化选中的部分（保持它对外的作用，改进做法）"),
    ("change", "修改选中部分的做法"),
    ("before", "在选中部分之前插入一个新步骤"),
    ("after", "在选中部分之后插入一个新步骤"),
    ("config", "修改选中接口模块的配置或用法（引脚、速率、中断、DMA、权限、参数……）"),
    ("remove", "去掉选中的部分（先说明会影响哪些步骤，再动手）"),
    ("ask", "先解释选中部分现在怎么做、为什么这样做，不改代码"),
]
func actionLine(_ key: String) -> String { (actionKinds.first { $0.key == key } ?? actionKinds[0]).line }

/// Goals are kept, and written into the change order, as the Chinese word.
public let goalKinds: [(word: String, key: String)] = [
    ("更准", "accurate"), ("更快", "faster"), ("更省钱", "cheaper"), ("更稳", "steadier"), ("更省资源", "lighter"), ("更好维护", "maintainable"),
]
public func goalShown(_ goal: String) -> String { goalKinds.first { $0.word == goal }.map { tr("goal-\($0.key)") } ?? goal }

/// How a step relates to a module, strongest first.
public let howKinds: [(word: String, key: String)] = [
    ("收", "receive"), ("读", "read"), ("写", "write"), ("配置", "configure"), ("用", "use"), ("中断", "interrupt"),
]
public func howRank(_ how: String) -> Int { howKinds.firstIndex { $0.word == how } ?? -1 }
public func inbound(_ how: String) -> Bool { ["收", "读", "中断"].contains(how) }
public func howShown(_ how: String) -> String { howKinds.first { $0.word == how }.map { tr("how-\($0.key)") } ?? how }
public func flowLink(module: String, how: String) -> String {
    tr("flow-module-link", ["module": module, "how": howKinds.first { $0.word == how }.map { tr("flow-verb-\($0.key)") } ?? data(how)])
}

public struct Basket: Readable, Equatable {
    public var difference: ProposalItem?
    public var approval: String?
    public var ids: [String] = []
    public var action = ""
    public var goals: [String] = []
    public var note = ""
    public init(ids: [String] = [], action: String = "", goals: [String] = [], note: String = "", difference: ProposalItem? = nil, approval: String? = nil) {
        (self.ids, self.action, self.goals, self.note, self.difference, self.approval) = (ids, action, goals, note, difference, approval)
    }
    public init(_ json: JSON) {
        difference = json.at("difference")
        approval = json.at("approval")
        ids = json.at("ids")
        action = json.at("action")
        goals = json.at("goals")
        note = json.at("note")
    }
    public var json: JSON {
        [
            "difference": difference?.json ?? .null, "approval": JSON(approval), "ids": JSON(ids), "action": JSON(action),
            "goals": JSON(goals), "note": JSON(note),
        ]
    }
}

public func splitAnchor(_ anchor: String) -> (file: String, name: String) {
    guard let colon = anchor.firstIndex(of: ":") else { return (anchor.trimmed, "") }
    return (anchor[..<colon].trimmingCharacters(in: .whitespaces), anchor[anchor.index(after: colon)...].trimmingCharacters(in: .whitespaces))
}

/// The map as the engine exports it, and what the pages look up in it.
public final class MapData {
    public struct User {
        public let step: String
        public let link: LinkInfo
    }

    /// Another one for each reading, to tell them apart.
    public let serial = UUID()
    public let doc: MapDoc
    public let path: String
    public let project: String
    public let root: String
    public let lanes: [Lane]
    public var features: Guide?
    public var signals: SignalOverlay?
    public var overlay: ActivitySnapshot
    private var stepAt: [String: (Int, Int)] = [:]
    private var stageAt: [String: Int] = [:]
    private var moduleAt: [String: Int] = [:]
    private var laneAt: [String: Int] = [:]
    /// module id → every step that touches it.
    public private(set) var users: [String: [User]] = [:]
    private var rank: [String: Int] = [:]
    public let recent: Set<String>
    private var displayRoles = Ordered<String>()

    public init(_ source: MapDoc, path: String) {
        var doc = source
        let folder = parent(parent(path))
        self.path = path
        project = doc.project.isBlank ? fileName(folder) : doc.project
        var root = (doc.root ?? ".").replacingOccurrences(of: "\\", with: "/")
        while root.hasSuffix("/") { root.removeLast() }
        self.root = root
        if doc.repo.isEmpty { doc.repo = folder }
        if doc.lanes.isEmpty {
            var one = Lane()
            one.label = tr("nav-flow")
            lanes = [one]
        } else {
            lanes = doc.lanes
        }
        for (i, s) in doc.stages.enumerated() {
            stageAt[s.id] = i
            for (j, n) in s.nodes.enumerated() {
                stepAt[n.id] = (i, j)
                rank[n.id] = rank.count
            }
        }
        for (i, m) in doc.modules.enumerated() {
            moduleAt[m.id] = i
            rank[m.id] = rank.count
            users[m.id] = []
        }
        for (step, mods) in doc.resolved.links {
            for (module, info) in mods {
                var info = info
                if info.how.isEmpty {
                    info.how = "用"
                    doc.resolved.links[step]![module] = info
                }
                users[module]?.append(User(step: step, link: info))
            }
        }
        doc.resolved.team.roles = doc.resolved.team.roles.map { $0.with(agent: "") }
        recent = Set(doc.history.suffix(5).flatMap(\.ids))
        overlay = doc.activity
        doc.activity = ActivitySnapshot()
        for (i, l) in lanes.enumerated() { laneAt[l.id] = i }
        self.doc = doc
    }

    // MARK: Lookup

    public var stages: [Stage] { doc.stages }
    public var modules: [Module] { doc.modules }
    public lazy var nodes: [Step] = doc.stages.flatMap(\.nodes)
    public lazy var mainNodes: [Step] = doc.stages.filter(\.main).flatMap(\.nodes)
    public func step(_ id: String) -> Step? { stepAt[id].map { doc.stages[$0.0].nodes[$0.1] } }
    public func module(_ id: String) -> Module? { moduleAt[id].map { doc.modules[$0] } }
    public func stage(_ id: String) -> Stage? { stageAt[id].map { doc.stages[$0] } }
    public func stage(of step: String) -> Stage? { stepAt[step].map { doc.stages[$0.0] } }
    public func isStep(_ id: String) -> Bool { stepAt[id] != nil }
    public func isModule(_ id: String) -> Bool { moduleAt[id] != nil }
    public func has(_ id: String) -> Bool { isStep(id) || isModule(id) }
    public var problems: [String] { doc.resolved.problems }
    public func title(_ id: String) -> String { step(id)?.title ?? module(id)?.name ?? stage(id)?.name ?? id }
    public func slot(_ lane: String) -> Int { laneAt[lane] ?? 0 }
    public func lane(_ id: String) -> Lane { lanes[slot(id)] }
    public func rank(of id: String) -> Int { rank[id] ?? .max }

    /// The names the project gives its roles; true when they changed.
    public func setDisplayRoles(_ project: ProjectState?) -> Bool {
        let roles = project.flatMap { samePath($0.map, path) ? $0.roles : nil } ?? Ordered()
        defer { displayRoles = roles }
        return displayRoles != roles
    }
    public func displayRole(_ id: String) -> String { displayRoles[id] ?? role(id)?.label ?? id }
    /// A lane named after a project role uses the same name as the role card.
    public func laneName(_ lane: Lane) -> String {
        team.roles.first { ($0.sourceLabel ?? $0.label) == lane.label }.map { displayRole($0.id) } ?? lane.label
    }
    public func links(of step: String) -> Ordered<LinkInfo> { doc.resolved.links[step] ?? Ordered() }
    public func users(of module: String) -> [User] { users[module] ?? [] }

    /// The line a step moves along: the whole main path for main stages, its own stage otherwise; modules form one line.
    public func line(of id: String) -> [String] {
        guard let s = stage(of: id) else { return modules.map(\.id) }
        return (s.main ? mainNodes : s.nodes).map(\.id)
    }
    public func sorted(_ ids: some Sequence<String>) -> [String] {
        var seen = Set<String>()
        return ids.filter { has($0) && seen.insert($0).inserted }.enumerated()
            .sorted { (rank(of: $0.element), $0.offset) < (rank(of: $1.element), $1.offset) }.map(\.element)
    }

    public func rootPath(_ file: String) -> String { root.isEmpty || root == "." || file.hasPrefix("/") ? file : "\(root)/\(file)" }
    /// Where a code file is on disk, for opening it.
    public func diskPath(_ file: String) -> String {
        let inside = rootPath(file)
        return inside.hasPrefix("/") ? inside : fullPath(repo + "/" + inside)
    }
    public var repo: String { doc.repo }
    public func code(of id: String) -> [String] { step(id)?.code ?? module(id)?.code ?? [] }

    // MARK: Selection

    public func contiguous(_ ids: [String]) -> Bool {
        guard let first = ids.first, ids.allSatisfy(isStep) else { return false }
        let line = line(of: first), at = ids.compactMap(line.firstIndex(of:))
        return at.count == ids.count && zip(at, at.dropFirst()).allSatisfy { $1 == $0 + 1 }
    }
    public func label(_ ids: [String]) -> String {
        if ids.count < 2 { return ids.first ?? "" }
        return contiguous(ids) ? "\(ids[0])–\(ids[ids.count - 1])" : joined(ids)
    }
    public func around(_ ids: [String]) -> (before: Step?, after: Step?) {
        let steps = ids.filter(isStep)
        guard let a = steps.first, let b = steps.last else { return (nil, nil) }
        let (first, last) = (line(of: a), line(of: b))
        let i = first.firstIndex(of: a) ?? 0, j = last.firstIndex(of: b) ?? last.count
        return (i > 0 ? step(first[i - 1]) : nil, j + 1 < last.count ? step(last[j + 1]) : nil)
    }
    /// Everything reachable from the selection, not counting the selection, with the fewest hops.
    public func reach(_ ids: [String], up: Bool) -> [String: Int] {
        var out: [String: Int] = [:]
        for i in ids {
            guard let pair = doc.resolved.traces[i] else { continue }
            for (t, d) in up ? pair.up : pair.down where !ids.contains(t) { out[t] = min(d, out[t] ?? d) }
        }
        return out
    }
    public func codeGroups(_ ids: [String]) -> Ordered<[String]> {
        var groups = Ordered<[String]>()
        for anchor in ids.flatMap(code(of:)) {
            let (file, name) = splitAnchor(anchor)
            var names = groups[file] ?? []
            if !name.isEmpty, !names.contains(name) { names.append(name) }
            groups[file] = names
        }
        return groups
    }

    public func search(_ query: String) -> Set<String> {
        let terms = query.lowercased().split(whereSeparator: \.isWhitespace)
        if terms.isEmpty { return [] }
        func hit(_ parts: [String]) -> Bool {
            let hay = parts.joined(separator: " ").lowercased()
            return terms.allSatisfy { hay.contains($0) }
        }
        var found = Set<String>()
        for s in stages {
            for n in s.nodes where hit([n.id, n.title, n.what, n.state, n.timing, n.records, n.group, s.name, s.id] + n.settings + n.code) {
                found.insert(n.id)
            }
        }
        for m in modules {
            let config = m.config.map { "\($0.key)=\($0.value.word)" }, pins = m.pins.flatMap { $0.values.map(\.word) }
            if hit([m.id, m.name, m.kind, m.group, m.what] + m.code + m.match + config + pins) { found.insert(m.id) }
        }
        return found
    }

    // MARK: Change orders

    public var team: TeamInfo { doc.resolved.team }
    public func role(_ id: String) -> Role? { team.roles.first { $0.id == id } }
    /// The roles whose files a set of steps and modules touch, most files first.
    public func roles(of ids: [String]) -> [Role] {
        var count = Ordered<Int>()
        for owners in ids.compactMap({ team.owners[$0] }) {
            for (k, role) in owners.enumerated() { count[role, default: 0] += k == 0 ? 2 : 1 }
        }
        let order = count.enumerated().sorted { ($1.element.value, $0.offset) < ($0.element.value, $1.offset) }
        let roles = order.compactMap { role($0.element.key) }
        return roles.isEmpty ? Array(team.roles.prefix(1)) : roles
    }
    public func teamLine(_ ids: [String]) -> String {
        let roles = roles(of: ids)
        guard let first = roles.first else { return "" }
        let head =
            roles.count == 1
            ? "归\(first.title)" : "主要归\(first.title)，\(roles.dropFirst().map(\.title).joined(separator: "、"))负责其中属于他们的文件"
        let accepts = team.roles.first { a in !a.accepts.isEmpty && roles.contains { $0.id == a.accepts } }.map { "；\($0.title)验收" } ?? ""
        return "【分工】\(head)\(accepts)。只改自己负责的文件，别人的部分写成改动单交过去。"
    }

    public func brief(_ ids: [String], action: String, goals: [String], note: String, howto: Bool) -> String {
        let ids = sorted(ids)
        if ids.isEmpty { return "" }
        let (prev, next) = around(ids)
        var places: [String] = []
        for i in ids {
            let w = stage(of: i).map { "\($0.id) \($0.name)" } ?? "接口 · \(module(i)?.group ?? "")"
            if !places.contains(w) { places.append(w) }
        }
        var o = ["【改动位置】\(label(ids))（\(project) 架构地图 · \(places.joined(separator: "、"))）"]
        for i in ids {
            if let n = step(i) {
                o.append("  - \(i) \(n.title)")
            } else if let m = module(i) {
                o.append("  - \(i) \(m.name)（接口模块，\(m.kind)）")
            }
        }
        o.append("【动作】\(actionLine(action))")
        let team = teamLine(ids)
        if !team.isEmpty { o.append(team) }
        if !goals.isEmpty { o.append("【目标】\(goals.joined(separator: "、"))") }
        o.append("【要改的】\(note.isBlank ? "（见下面我的说明）" : note.trimmed)")
        o.append("【现在怎么做】")
        for i in ids {
            if let n = step(i) {
                if !n.what.isEmpty { o.append("  - \(i)：\(n.what)") }
                continue
            }
            guard let m = module(i) else { continue }
            if !m.what.isEmpty { o.append("  - \(i)：\(m.what)") }
            let config = m.config.prefix(12).map { "\($0.key)=\($0.value.word)" }
            if !config.isEmpty { o.append("  - \(i) 配置：\(config.joined(separator: "；"))") }
            func get(_ fields: Ordered<JSON>, _ key: String) -> String { fields[key]?.word ?? "" }
            if !m.pins.isEmpty {
                let pins = m.pins.map { "\(get($0, "pin")) \(get($0, "signal"))".trimmed }
                o.append("  - \(i) 引脚：\(pins.joined(separator: "、"))")
            }
            if !m.irq.isEmpty {
                let irq = m.irq.map { "\(get($0, "name")) 优先级 \(get($0, "priority"))" }
                o.append("  - \(i) 中断：\(irq.joined(separator: "、"))")
            }
            if !m.dma.isEmpty {
                let dma = m.dma.map { $0.values.map(\.word).joined(separator: " ") }
                o.append("  - \(i) DMA：\(dma.joined(separator: "；"))")
            }
            let users = users(of: i)
            if !users.isEmpty { o.append("  - 用到 \(i) 的步骤：\(users.map { "\($0.step)（\($0.link.how)）" }.joined(separator: "、"))") }
        }
        var mods = Ordered<Set<String>>()
        for i in ids {
            for (m, info) in links(of: i) { mods[m, default: []].insert(info.how) }
        }
        if !mods.isEmpty {
            let used = mods.map { "\(title($0.key))（\($0.key)，\($0.value.sorted().joined(separator: "/"))）" }
            o.append("【涉及接口】\(used.joined(separator: "、"))")
        }
        o.append("【代码】")
        for (file, names) in codeGroups(ids) {
            o.append("  - \(rootPath(file))" + (names.isEmpty ? "" : "  \(names.joined(separator: "、"))"))
        }
        if prev != nil || next != nil {
            func named(_ n: Step?) -> String { n.map { "\($0.id) \($0.title)" } ?? "无" }
            o.append("【前后】\(named(prev)) → [选中部分] → \(named(next))")
        }
        let steps = ids.compactMap(step)
        var states: [String] = []
        for n in steps where !n.state.isEmpty && !states.contains(n.state) { states.append(n.state) }
        let timing = steps.filter { !$0.timing.isEmpty }.map { "\($0.id) \($0.timing)" }
        let settings = Set(steps.flatMap(\.settings)).sorted()
        if !states.isEmpty { o.append("【状态】\(states.joined(separator: "；"))") }
        if !timing.isEmpty { o.append("【时序】\(timing.joined(separator: "；"))") }
        if !settings.isEmpty { o.append("【相关设置】\(settings.joined(separator: "、"))") }
        let down = sorted(reach(ids, up: false).keys)
        if !down.isEmpty {
            o.append("【会波及】\(down.prefix(24).joined(separator: "、"))" + (down.count > 24 ? " 等 \(down.count) 处" : ""))
        }
        if howto { o.append(self.howto(ids) + Words.replyLine) }
        return o.joined(separator: "\n")
    }

    /// The files an order covers, relative to the repository: what its 【代码】 lists.
    public func scopeFiles(_ ids: [String]) -> [String] { codeGroups(ids).keys.map(rootPath).filter { !$0.hasPrefix("/") } }

    public func howto(_ ids: [String]) -> String {
        var tool = "\"\(doc.tool.isEmpty ? "coevon" : doc.tool)\""
        // A map kept outside the code's repository has to be named, or the tool would look for docs/arch-map.json in the repo.
        if !samePath("\(repo)/docs/arch-map.json", path) { tool += " --map \"\(path)\"" }
        let label = ids.isEmpty ? "<编号>" : label(ids).replacingOccurrences(of: tr("list-sep"), with: " ")
        return """
            【范围】只读、只改上面【代码】里列出的文件；要动别的文件，先说明为什么。
            【做法】在 \(repo) 里先运行 \(tool) where \(label) 看这一段，\(tool) impact 看波及范围，再读代码。\(doc.rules.isEmpty ? "" : "\(doc.rules)。")\
            改完运行 \(tool) touched，回复里列出动到的步骤和模块编号；流程变了就更新 docs/arch-map.json 并 build，再用 record 记下这次改动。
            """
    }

    public func text(basket: [Basket]) -> String {
        var parts = ["【改动清单】\(project) 架构地图，共 \(basket.count) 条。按顺序做；每条做完说明改了什么、动到哪些编号。"]
        if !team.roles.isEmpty {
            let duties = team.roles.map { r in
                "\(r.title)：" + (r.accepts.isEmpty ? "做自己负责的部分并写交付单" : "做自己负责的部分，验收\(role(r.accepts)?.label ?? r.accepts)的交付")
            }
            parts.append("【分工】\(duties.joined(separator: "；"))；用户：\(team.user)")
        }
        var all: [String] = []
        for (k, b) in basket.enumerated() {
            let ids = b.ids.filter(has)
            parts += ["", "—— 第 \(k + 1) 条 ——"]
            parts.append(
                b.difference.map { "【已批准地图差异 \($0.key)】\n\(b.note)" } ?? brief(ids, action: b.action, goals: b.goals, note: b.note, howto: false))
            all += ids
        }
        parts += ["", howto(sorted(all)) + Words.replyLine]
        return parts.joined(separator: "\n")
    }
}
