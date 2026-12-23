import Foundation

/// One difference in a map proposal, as the agent wrote it.
public struct ProposalItem: Readable, Equatable {
    public var key = ""
    public var op = ""
    public var id: String?
    public var code: [String]?
    public var fields = Ordered<JSON>()

    public init(key: String, op: String) { (self.key, self.op) = (key.trimmed, op) }
    public init(_ json: JSON) {
        guard var f = json.object else { return }
        key = String(f["key"] ?? .null)
        op = String(f["op"] ?? .null)
        id = Optional(f["id"] ?? .null)
        code = Optional(f["code"] ?? .null)
        for k in ["key", "op", "id", "code"] { f[k] = nil }
        fields = f
    }
    public var json: JSON {
        var out: Ordered<JSON> = ["key": JSON(key), "op": JSON(op)]
        if let id { out["id"] = JSON(id) }
        if let code { out["code"] = JSON(code) }
        for (k, v) in fields { out[k] = v }
        return .object(out)
    }
    public func field(_ key: String) -> String? { fields[key]?.string }
    public func flag(_ key: String) -> Bool { fields[key] == .bool(true) }
    public func list(_ key: String) -> [String] { (fields[key]?.array ?? []).map { $0.string ?? "" } }
    /// The words of a list field; nil when it is not a list of words.
    fileprivate func words(_ key: String) -> [String]? {
        guard let v = fields[key] else { return [] }
        guard let list = v.array else { return nil }
        let words = list.compactMap { $0.string?.trimmed }.filter { !$0.isEmpty }
        return words.count == list.count ? words : nil
    }

    static func fields(of op: String) -> [String]? {
        switch op {
        case "add_step": ["id", "stage", "title", "what", "code", "modules"]
        case "add_module": ["id", "name", "kind", "group", "what", "code", "via"]
        case "retire": ["id", "destination"]
        case "flow": ["group", "from", "to", "label", "remove"]
        default: nil
        }
    }
    /// Whether the entry holds something the form has no field for.
    public var needsJSON: Bool {
        guard let allowed = Self.fields(of: op) else { return true }
        if id != nil && !allowed.contains("id") || code != nil && !allowed.contains("code") { return true }
        for (k, v) in fields {
            if !allowed.contains(k), k != "depends_on" { return true }
            switch k {
            case "stage", "title", "what", "name", "kind", "group", "destination", "from", "to", "label": if v.string == nil { return true }
            case "modules", "via", "depends_on": if words(k) == nil { return true }
            case "remove": if v.bool == nil { return true }
            default: break
            }
        }
        guard op == "flow" else { return false }
        switch field("group") {
        case "links", "loops": return false
        case "handoff": return fields.has("to") || fields["remove"]?.truthy ?? false
        default: return true
        }
    }

    public var summary: String {
        func f(_ k: String) -> String { field(k) ?? "" }
        let id = id ?? ""
        switch op {
        case "add_step": return tr("run-new-step-stage", ["id": id, "field": f("stage"), "field2": f("title")])
        case "add_module": return tr("run-new-interface-module", ["id": id, "field": f("name")])
        case "retire": return tr("run-retire-step-moved", ["id": id, "field": f("destination")])
        case "flow" where f("group") == "handoff": return tr("run-stage-s-handoff-becomes", ["field": f("from"), "field2": f("label")])
        case "flow":
            let what = tr(
                "run-text-2",
                [
                    "flag": tr(flag("remove") ? "run-remove" : "run-add"), "field": tr(f("group") == "loops" ? "run-loop" : "run-jump"),
                    "field2": f("from"), "field3": f("to"),
                ])
            return f("label").isEmpty ? what : what + tr("run-text-3", ["label": f("label")])
        default: return "\(op) \(id)"
        }
    }
    public var detail: String {
        func f(_ k: String) -> String { (field(k) ?? "").trimmed }
        var bits: [String] = []
        if !f("kind").isEmpty { bits.append(tr("run-kind", ["kind": f("kind")])) }
        if !f("group").isEmpty, op == "add_module" { bits.append(tr("run-group", ["group": f("group")])) }
        if !f("what").isEmpty { bits.append(f("what")) }
        if let code, !code.isEmpty {
            bits.append(tr("run-code") + joined(code.prefix(3)) + (code.count > 3 ? tr("details-in-all", ["count": code.count]) : ""))
        }
        for (key, label) in [("modules", "run-modules"), ("via", "run-via"), ("depends_on", "run-depends-on")] where !list(key).isEmpty {
            bits.append(tr(label) + joined(list(key)))
        }
        return bits.joined(separator: " · ")
    }
}

extension ActivityEvent {
    public var items: [ProposalItem] { data["items"].array.map { $0.map { ProposalItem($0) } } ?? [] }
    public var version: Int { max(0, data["version"].int ?? 0) }
    private static let ends = ["from", "to", "destination"]
    public func touches(_ id: String) -> Bool {
        func hit(_ items: [ProposalItem]) -> Bool {
            items.contains { i in
                i.id == id || Self.ends.contains { i.field($0) == id } || i.list("via").contains(id)
                    || i.list("modules").contains { $0.prefix { $0 != ":" } == id }
            }
        }
        return data.strings("steps").contains(id) || hit(items) || Activity.view.drafts[self.id].map(hit) ?? false
    }
    public func related(_ items: [ProposalItem]) -> [String] {
        var ids = data.strings("steps")
        for i in self.items + items {
            ids += [i.id].compactMap { $0 } + Self.ends.compactMap(i.field) + i.list("via") + i.list("modules").map { String($0.prefix { $0 != ":" }) }
        }
        var seen = Set<String>()
        return ids.filter { !$0.isBlank && seen.insert($0).inserted }
    }
}
extension TaskActivity {
    public var isOpen: Bool { status == "running" || status == "returned" }
}

private var titles: [String: String] = [:]
public func nameTasks(_ state: TasksState?) {
    titles = Dictionary((state?.cards ?? []).compactMap { c in c.title.flatMap { $0.isEmpty ? nil : (c.id, $0) } }) { $1 }
}
/// A task by what it is about; its id when it has no title.
public func taskName(_ id: String) -> String { titles[id] ?? id }

extension UsageView {
    public var line: String { short.flatMap { $0.isEmpty ? nil : $0 } ?? text }
}
extension ProjectState {
    public func roleName(_ id: String) -> String { roles[id] ?? id }
}
extension RoleSetting {
    /// As the service keeps it: some names there are written with an underscore.
    public var json: JSON {
        [
            "provider": JSON(provider), "model": JSON(model), "effort": JSON(effort), "reviewer": JSON(reviewer),
            "review_agent": JSON(reviewAgent), "review_model": JSON(reviewModel), "review_effort": JSON(reviewEffort),
        ]
    }
}

/// What agents have been doing on the map: the engine's activity snapshot, and how it adds up for each step. The person can
/// look at one task alone, preview what a choice reaches, and edit a proposal before deciding on it.
public enum Activity {
    /// The agents working beside any task, straight in the project's folder.
    public static let main = "@main"
    public enum Mark: Equatable { case done, planned, extra }

    public struct Looking: Equatable {
        /// One task alone, `main`, or everything.
        public var filter: String?
        /// Items a choice on another page reaches; the map shows only these bright.
        public var preview: Set<String>?
        /// Plan against what was touched, by step.
        public var marks: [String: Mark]?
        /// Proposals the person has edited but not decided.
        public var drafts: [String: [ProposalItem]] = [:]
        public init() {}
    }
    public private(set) static var view = Looking()
    private static var listeners: [() -> Void] = []
    public static func onChange(_ act: @escaping () -> Void) { listeners.append(act) }
    private static func change(_ edit: (inout Looking) -> Void) {
        let before = view
        edit(&view)
        if view != before { listeners.forEach { $0() } }
    }
    public static func filter(_ task: String?) { change { $0.filter = task } }
    public static func preview(_ ids: Set<String>?) {
        change {
            $0.preview = ids
            $0.marks = nil
        }
    }
    public static func mark(_ marks: [String: Mark]?) {
        let marks = marks.flatMap { $0.isEmpty ? nil : $0 }
        guard view.marks != marks else { return }
        change {
            $0.preview = marks.map { Set($0.keys) }
            $0.marks = marks
        }
    }
    public static func draft(_ proposal: String, _ items: [ProposalItem]?) { change { $0.drafts[proposal] = items } }
    public static func clearDrafts() { change { $0.drafts = [:] } }
    public static func items(_ p: ActivityEvent) -> [ProposalItem] { view.drafts[p.id] ?? p.items }

    // MARK: How it adds up

    public struct Question {
        public let event: ActivityEvent
        public let task: TaskActivity?
    }
    public struct StepRun {
        public init() {}
        struct Progress {
            let task: String?
            let agent: String
            let at: String
            let words: String
        }
        public var status: String?
        public var failed: StepJudgment?
        public var checks: [StepJudgment] = []
        public var claims: [String] = []
        var steps: [Progress] = []
        public var test: String?
        public var questions: [Question] = []

        public var progress: String {
            steps.map { p in
                var head: [String] = []
                if steps.count > 1 {
                    // A task is named by what it is about, never by its id.
                    head.append(p.task.map { taskName($0) == $0 ? tr("run-task-2") : tr("run-task", ["named": taskName($0)]) } ?? tr("run-workspace"))
                }
                if !p.agent.isBlank { head.append(provider(p.agent)) }
                let at = shortTime(p.at)
                if !at.isEmpty { head.append(at) }
                return head.isEmpty ? p.words : tr("run-text", ["join": head.joined(separator: " · "), "text": p.words])
            }.joined(separator: tr("assembly-warning-sep"))
        }
        public var kind: String? {
            guard let failed else { return status }
            return failed.result == "无法判定" ? "undetermined" : "failed"
        }
        public var claimsLine: String {
            var seen = Set<String>()
            return joined(claims.filter { seen.insert($0).inserted })
        }
        /// Who claimed the step and how far they say it got.
        public var said: [String] {
            let (own, progress) = (claims.isEmpty ? [] : [tr("details-claimed-agent-says") + claimsLine], progress)
            return progress.isEmpty ? own : own + [tr(claims.isEmpty ? "graph-progress-agent-says" : "graph-progress") + progress]
        }
        /// What the review did not pass, and how many more.
        public var failure: String? {
            guard let j = failed else { return nil }
            let last = Dictionary(checks.map { ($0.key, $0.result) }) { $1 }
            let count = last.values.filter { $0 != "通过" }.count
            let said = tr(
                "graph-review", ["resultLabel": Activity.resultLabel(j.result), "checkLabel": Activity.checkLabel(j.key), "reason": j.reason])
            return count > 1 ? said + tr("graph-not-passed-in-all", ["failedCount": count]) : said
        }
    }

    public static func sources(_ now: ActivitySnapshot) -> [(snapshot: ActivitySnapshot, task: TaskActivity?)] {
        let filter = view.filter
        var out: [(snapshot: ActivitySnapshot, task: TaskActivity?)] = filter == nil || filter == main ? [(now, nil)] : []
        if filter == main { return out }
        for t in now.tasks where filter.map({ $0 == t.id }) ?? t.isOpen {
            if let o = t.overlay { out.append((o, t)) }
        }
        return out
    }

    public static func steps(_ d: MapData) -> [String: StepRun] {
        func rank(_ s: String?) -> Int { ["reading", "pending", "modified", "returned"].firstIndex(of: s ?? "").map { $0 + 1 } ?? 0 }
        func worse(_ j: StepJudgment?) -> Int { j == nil || j?.result == "通过" ? 0 : j?.result == "不通过" ? 2 : 1 }
        // A task's tests describe its own worktree: shown only when the map shows that task alone.
        let taskTests = view.filter != nil && view.filter != main
        var out: [String: StepRun] = [:]
        for (snapshot, task) in sources(d.overlay) {
            for (id, s) in snapshot.steps where d.isStep(id) {
                var r = out[id] ?? StepRun()
                if rank(s.status) > rank(r.status) { r.status = s.status }
                for j in s.judgments.values + [s.verdict].compactMap({ $0 }) where worse(j) > worse(r.failed) { r.failed = j }
                r.checks += s.judgments.values
                let claims = s.claims.enumerated().sorted { ($1.element.value, $0.offset) < ($0.element.value, $1.offset) }.map(\.element.key)
                r.claims += claims.map { agent in
                    task.map { tr("run-task-3", ["agent": agent, "of": taskName($0.id)]) } ?? tr("run-workspace-2", ["agent": agent])
                }
                if !s.progress.isEmpty { r.steps.append(.init(task: task?.id, agent: s.progressAgent, at: s.progressAt, words: s.progress)) }
                out[id] = r
            }
            for q in snapshot.questions {
                for id in q.data.strings("steps") where d.isStep(id) { out[id, default: StepRun()].questions.append(.init(event: q, task: task)) }
            }
            if (task != nil) == taskTests {
                for (id, test) in snapshot.tests where d.isStep(id) && ["green", "red", "stale"].contains(test) { out[id, default: StepRun()].test = test }
            }
        }
        return out
    }

    public static func proposals(_ d: MapData, all: Bool = false) -> [(event: ActivityEvent, task: TaskActivity?)] {
        let now = d.overlay
        let from = all ? [(snapshot: now, task: nil)] + now.tasks.compactMap { t in t.overlay.map { (snapshot: $0, task: t) } } : sources(now)
        return from.flatMap { s in s.snapshot.proposals.filter { $0.kind == "proposal" }.map { (event: $0, task: s.task) } }
    }

    /// Newest first; of two at one time, the later one in the list.
    private static func newest<T>(_ list: [T], _ at: (T) -> String) -> [T] {
        list.enumerated().map { (moment(at($0.element)) ?? .min, $0.offset, $0.element) }.sorted { ($0.0, $0.1) > ($1.0, $1.1) }.map(\.2)
    }
    /// Logs, call traces and captures kept on a module, newest first.
    public static func evidence(_ d: MapData, module: String) -> [(event: ActivityEvent, task: TaskActivity?)] {
        newest(sources(d.overlay).flatMap { s in (s.snapshot.moduleEvidence[module] ?? []).map { (event: $0, task: s.task) } }) { $0.event.at }
    }

    public struct Decision: Equatable {
        public var agent: String
        public var question: String
        public var answer: String
        public var options: [String]
        public var ids: [String]
        public var at: String
        public var task: String?
    }
    public static func decisions(_ d: MapData, step: String) -> [Decision] {
        var list: [Decision] = []
        func add(_ row: Decision) {
            func same(_ x: Decision) -> Bool {
                (x.at, x.agent, x.question, x.answer) == (row.at, row.agent, row.question, row.answer) && x.ids == row.ids
            }
            if row.ids.contains(step), !list.contains(where: same) { list.append(row) }
        }
        for h in d.doc.history where h.kind == "decision" {
            add(Decision(agent: h.agent, question: h.question, answer: h.answer, options: h.options, ids: h.ids, at: h.at))
        }
        for task in sources(d.overlay).compactMap(\.task) {
            for e in readJSON(task.map)?["history"].array ?? [] where e.text("kind") == "decision" {
                add(
                    Decision(
                        agent: e["agent"].word, question: e["question"].word, answer: e["answer"].word, options: e.strings("options"),
                        ids: e.strings("ids"), at: e["at"].word, task: task.id))
            }
        }
        return newest(list, \.at)
    }

    // MARK: Words

    public static func shortTime(_ at: String) -> String { moment(at).map(when) ?? at.trimmed }
    public static func provider(_ id: String) -> String { Agents.name(id) }

    public static func label(_ kind: String) -> String {
        switch kind {
        case "reading": tr("run-reading")
        case "modified": tr("nav-changes")
        case "pending": tr("run-waiting-for-review")
        case "returned": tr("tasks-sent-back")
        case "failed": tr("run-not-passed")
        case "undetermined": tr("run-can-t-tell")
        default: ""
        }
    }
    public static func testLabel(_ test: String) -> String {
        switch test {
        case "green": tr("run-tests-pass")
        case "red": tr("run-tests-fail")
        case "stale": tr("run-tests-expired")
        default: ""
        }
    }
    public static func resultLabel(_ result: String) -> String {
        switch result {
        case "通过": tr("tasks-passed")
        case "不通过": tr("run-not-passed")
        case "无法判定": tr("run-can-t-tell")
        default: result
        }
    }
    public static func markLabel(_ mark: Mark) -> String {
        switch mark {
        case .done: tr("run-in-plan-changed")
        case .planned: tr("run-in-plan-not-changed")
        case .extra: tr("run-changed-outside-plan")
        }
    }
    public static func statusText(_ status: String) -> String {
        switch status {
        case "running": tr("run-running")
        case "waiting": tr("run-waiting")
        case "returned": tr("run-sent-back-redo")
        case "accepted": tr("run-passed-review")
        case "completed": tr("run-done")
        case "finished": tr("run-ran-end-no-verdict")
        case "stopped": tr("run-stopped")
        case "failed": tr("run-failed")
        case "merged": tr("run-merged")
        default: status
        }
    }
    public static func agentStatus(_ status: String) -> String {
        switch status.trimmed.lowercased() {
        case "running": "running"
        case "failed", "error", "stopped", "cancelled", "canceled": "failed"
        case "completed", "done", "accepted", "passed", "finished", "merged": "completed"
        default: "waiting"
        }
    }
    public static func agentStatusText(_ status: String) -> String {
        switch agentStatus(status) {
        case "running": tr("run-running-2")
        case "failed": tr("run-failed")
        case "completed": tr("run-done-2")
        default: tr("run-waiting-2")
        }
    }

    public static let criteria: [(key: String, title: String, hint: String)] = [
        ("io", "run-inputs-outputs", "run-what-takes-in-hands"), ("invariants", "run-invariants", "run-conditions-must-hold-at"),
        ("budget", "run-performance-budget", "run-limits-on-time-memory"), ("red_lines", "tasks-red-lines", "run-things-must-never-do"),
    ]
    public static func criterionLabel(_ key: String) -> String { criteria.first { $0.key == key }.map { tr($0.title) } ?? key }
    public static func checkLabel(_ key: String) -> String {
        if key.hasPrefix("diff/") { return tr("run-approved-difference") + key.dropFirst(5) }
        guard let cut = key.firstIndex(of: "/") else { return tr("run-general-delivery-standard", ["key": key]) }
        return "\(key[..<cut]) · \(criterionLabel(String(key[key.index(after: cut)...])))"
    }

    // MARK: Whether a proposal can be approved

    private static func isStepId(_ id: String, stage: String) -> Bool {
        guard id.hasPrefix(stage) else { return false }
        var rest = id.dropFirst(stage.count)
        if let last = rest.last, last.isASCII, last.isLowercase { rest = rest.dropLast() }
        return !rest.isEmpty && rest.allSatisfy { $0.isASCII && $0.isNumber }
    }
    private static func isModuleId(_ id: String) -> Bool {
        !id.isEmpty && !id.hasPrefix("-") && id.utf8.allSatisfy { (97...122).contains($0) || (48...57).contains($0) || $0 == 45 }
    }

    public static func validate(_ d: MapData, _ items: [ProposalItem]) -> [String] {
        if items.isEmpty { return [tr("run-proposal-needs-at-least")] }
        var problems: [String] = []
        let stages = Set(d.stages.map(\.id)), steps = Set(d.nodes.map(\.id))
        var modules = Set(d.modules.map(\.id))
        var known = stages.union(steps).union(modules)
        var reserved = known.union(readJSON(d.path)?["retired"].object?.keys ?? [])
        var keys = Set<String>(), leaving = Set<String>(), slots = Set<[String?]>()
        for i in items {
            let key = i.key.trimmed
            func blank(_ k: String) -> Bool { i.field(k)?.isBlank ?? true }
            func say(_ id: String) { problems.append(tr(id, ["key": key])) }
            if key.isEmpty {
                problems.append(tr("run-difference-has-no-key"))
                continue
            }
            if key != i.key { say("run-difference-key-has-spaces") }
            if !keys.insert(key).inserted {
                say("run-difference-key-used-twice")
                continue
            }
            guard let allowed = ProposalItem.fields(of: i.op) else {
                problems.append(tr("run-operation-in-change-isn", ["key": key, "op": i.op]))
                continue
            }
            var unknown = i.fields.keys.filter { !allowed.contains($0) && $0 != "depends_on" }
            if i.id != nil, !allowed.contains("id") { unknown.append("id") }
            if i.code != nil, !allowed.contains("code") { unknown.append("code") }
            if !unknown.isEmpty {
                problems.append(tr("run-change-has-content-isn", ["key": key, "join": joined(unknown)]))
                continue
            }
            let id = i.id ?? ""
            switch i.op {
            case "add_step", "add_module":
                if id.isBlank {
                    say("run-difference-has-no-id")
                    continue
                }
                if id.trimmed != id { say("run-difference-s-id-has") }
                if reserved.contains(id) {
                    problems.append(tr("run-difference-in-use-or", ["key": key, "id": id]))
                    continue
                }
                if i.op == "add_step" {
                    if !(i.field("stage").map { stages.contains($0) && isStepId(id, stage: $0) } ?? false) {
                        problems.append(tr("run-difference-isn-t-valid", ["key": key, "id": id]))
                    }
                    if blank("title") { say("run-difference-has-no-title") }
                    if blank("what") { say("run-difference-has-no-what") }
                    if i.code?.isEmpty ?? true { say("run-difference-new-step-needs") }
                } else {
                    if !isModuleId(id) { problems.append(tr("run-difference-isn-t-valid-2", ["key": key, "id": id])) }
                    if blank("name") { say("run-difference-has-no-name") }
                    modules.insert(id)
                }
                for reference in i.code ?? [] {
                    if reference.isBlank {
                        say("run-difference-code-location-can")
                        continue
                    }
                    let file = splitAnchor(reference).file.replacingOccurrences(of: "\\", with: "/")
                    if file.isEmpty || file.hasPrefix("/") || file.dropFirst().first == ":" || file.components(separatedBy: "/").contains("..") {
                        problems.append(tr("run-difference-code-location-must", ["key": key, "reference": reference]))
                    }
                }
                reserved.insert(id)
                known.insert(id)
            case "retire":
                if id.isBlank {
                    say("run-difference-doesn-t-say")
                } else if !steps.contains(id) || !leaving.insert(id).inserted {
                    problems.append(tr("run-difference-step-can-t", ["key": key, "id": id]))
                }
            default:
                let group = i.field("group") ?? ""
                switch group {
                case "handoff":
                    if !(i.field("from").map(stages.contains) ?? false) || i.fields.has("to") || i.fields["remove"]?.truthy ?? false {
                        say("run-difference-handoff-refers-stage")
                    }
                    if blank("label") { say("run-difference-has-no-handoff") }
                case "links", "loops":
                    if blank("from") || blank("to") { say("run-difference-needs-both-ends") }
                    if let r = i.fields["remove"], r.bool == nil { say("run-difference-remove-must-be") }
                default:
                    problems.append(tr("run-difference-unknown-kind-flow", ["key": key, "group": group]))
                    continue
                }
                if !slots.insert([group, i.field("from"), i.field("to")]).inserted { say("run-difference-several-differences-change") }
            }
        }
        let active = known.subtracting(leaving)
        for i in items {
            func say(_ id: String) { problems.append(tr(id, ["key": i.key])) }
            if let needs = i.words("depends_on") {
                if !needs.allSatisfy(keys.contains) { say("run-difference-refers-difference-doesn") }
            } else {
                say("run-difference-depends-on-must")
            }
            if i.op == "retire", !(i.field("destination").map(active.contains) ?? false) { say("run-difference-retirement-destination-doesn") }
            let via = i.words("via"), mods = i.words("modules")
            if via == nil { say("run-difference-via-must-be") }
            if mods == nil { say("run-difference-modules-must-be") }
            let named = (via ?? []) + (mods ?? []).map { String($0.prefix { $0 != ":" }) }
            if !named.allSatisfy(modules.contains) { say("run-difference-refers-interface-module") }
            guard i.op == "flow" else { continue }
            let removing = i.flag("remove"), ends = [i.field("from"), i.field("to")]
            if !ends.compactMap({ $0 }).allSatisfy((removing ? known : active).contains) { say("run-difference-flow-refers-something") }
            let edges = i.field("group") == "links" ? d.doc.links : i.field("group") == "loops" ? d.doc.loops : []
            if removing, !edges.contains(where: { $0.from == ends[0] && $0.to == ends[1] }) { say("run-difference-flow-remove-doesn") }
        }
        var seen = Set<String>()
        return problems.filter { seen.insert($0).inserted }
    }
}
