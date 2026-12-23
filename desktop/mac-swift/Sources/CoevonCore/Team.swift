import Foundation

/// The team's words: who is on it, and what a run did round by round, without the paths, ids and digests of the engine.
public enum Team {
    public static func say(_ key: String) -> String { tr("collab-\(key.lowercased())") }
    /// A refusal of the team, said in words; anything else already is.
    public static func error(_ text: String) -> String {
        guard text.hasPrefix("TEAM_") else { return text }
        let code = text.prefix { $0 != ":" }.trimmingCharacters(in: .whitespaces).lowercased().replacingOccurrences(of: "_", with: "-")
        let id = "collab-\(code)", said = tr(id)
        return said == id ? say("issue-invalid") : said
    }
    public static func client(_ id: String) -> String { id == "codex" ? "Codex" : id == "claude" ? "Claude" : "Antigravity" }
    public static func role(_ member: JSON) -> String {
        switch member.text("role") {
        case "Plan and summarize": say("role-plan")
        case "Implement": say("role-implement")
        case "Review": say("role-review")
        case "Implement second task": say("role-second")
        case let s: error(s)
        }
    }
    public static func name(_ member: JSON) -> String {
        let own = member.text("name"), id = member.text("id")
        if !own.isEmpty { return error(own) }
        if ["lead", "implement", "review", "second"].contains(id) { return say("name-\(id)") }
        let role = role(member)
        return role.isEmpty ? say("member") : role
    }
    public static func model(_ member: JSON) -> String {
        let m = member.text("model")
        return m == "default" ? say("default") : m
    }
    public static func issue(_ reason: String) -> String {
        let known = [
            "read-only-client": "read-only-reason", "empty": "issue-empty", "no-writable-scope": "issue-scope", "not-positive": "issue-positive",
            "bad-pattern": "issue-path", "unreachable": "issue-unreachable", "unknown-member": "issue-member", "no-writer": "issue-writer",
            "bad-edge": "issue-edge", "missing-review": "issue-review", "bad-member-id": "issue-member-id", "bad-version": "issue-version",
            "worktree-required": "issue-worktree", "confirmation-required": "issue-confirmation", "bad-json": "issue-file", "bad-field": "issue-field",
        ]
        return say(known[reason] ?? "issue-invalid")
    }
    /// The member an issue is about, from its path `members[2].role`.
    public static func issueMember(_ path: String) -> Int? {
        path.hasPrefix("members[") ? Int(path.dropFirst(8).prefix { $0 != "]" }) : nil
    }

    /// What an agent wrote, without the paths of this computer, digests and ids, and with the engine's codes in words.
    public static func safe(_ text: String) -> String {
        let c = Array(text)
        func at(_ i: Int) -> Character? { c.indices.contains(i) ? c[i] : nil }
        func wordy(_ c: Character) -> Bool { c.isLetter || c.isNumber || c == "_" }
        func hex(_ c: Character) -> Bool { c.isASCII && c.isHexDigit }
        func run(_ from: Int, _ ok: (Character) -> Bool) -> Int { c[from...].firstIndex { !ok($0) } ?? c.count }
        var out = "", i = 0
        while i < c.count {
            let before = at(i - 1)
            let drive = c[i].isASCII && c[i].isLetter && at(i + 1) == ":" && (at(i + 2) == "\\" || at(i + 2) == "/")
            let share = c[i] == "\\" && at(i + 1) == "\\"
            let root = c[i] == "/" && before?.isWhitespace ?? true
            if drive || share || root, let n = at(i + (drive ? 3 : share ? 2 : 1)), !n.isWhitespace {
                i = run(i) { !$0.isWhitespace }
                out += say("hidden")
                continue
            }
            guard !(before.map(wordy) ?? false), wordy(c[i]) else {
                out.append(c[i])
                i += 1
                continue
            }
            // 8-4-4-4-12
            var end = i, uuid = true
            for (n, length) in [8, 4, 4, 4, 12].enumerated() where uuid {
                if n > 0 {
                    uuid = at(end) == "-"
                    end += 1
                }
                guard uuid, end <= c.count else { break }
                let stop = run(end, hex)
                uuid = stop - end == length
                end = stop
            }
            uuid = uuid && !(at(end).map(wordy) ?? false)
            if !uuid { end = run(i, wordy) }
            let one = String(c[i..<end])
            if uuid || (32...64).contains(end - i) && one.allSatisfy(hex) {
                out += say("hidden")
            } else if one.hasPrefix("TEAM_"), one.count > 5, one.allSatisfy({ $0 == "_" || $0.isASCII && $0.isUppercase }) {
                out += error(one)
            } else {
                out += one
            }
            i = end
        }
        return out
    }

    /// The files of a list that are written from the repository's root, one to a line.
    public static func files(_ v: JSON) -> String {
        (v.array ?? []).map(\.word).filter { !$0.isEmpty && !$0.hasPrefix("/") && !$0.hasPrefix("\\") && !$0.contains(":") }.map(error)
            .joined(separator: "\n")
    }
    /// A phase is a word, or a word with its reason.
    public static func phase(_ v: JSON) -> (name: String, why: String) {
        if let o = v.object { return o.first { _ in true }.map { ($0.key, error($0.value.string ?? "")) } ?? ("", "") }
        return (v.string ?? "", "")
    }

    /// One round of a run.
    public struct Round: Equatable {
        public struct Part: Equatable {
            public let label: String
            public let words: String
        }
        public struct Usage: Equatable {
            public let short: String
            public let text: String
        }
        public var number: Int
        public var title: String
        public var active: Bool
        public var parts: [Part]
        public var usage: Usage?
        public var rejected: String?
        public var warnings: [String]
    }

    private static func warning(_ e: JSON) -> String {
        let body = e["body"]
        switch e.text("kind") {
        case "originalCheckoutChanged": return say("directory-changed")
        case "dispatched":
            let why = body.text("returnReason")
            if why == "TEAM_PAIR_LIMIT" { return say("pair-limit") }
            return why.isEmpty && body["returned"] == true ? say("returned") : error(why)
        case "memberBlocked", "invalidHandoff", "roundEnded", "dispatchEnded":
            let code = [body.text("code"), body.text("reason")].first { !$0.isEmpty }
            return code.map(error) ?? phase(body["phase"].isNull ? body : body["phase"]).why
        case "interrupted": return say("team-interrupted")
        case "discarded" where body["hadUncommittedChanges"] == true: return say("discard-dirty")
        default: return ""
        }
    }

    /// What was said before the first round, and the rounds in order. `brief` is what the run was asked.
    public static func rounds(_ run: JSON, brief: String) -> (before: [String], rounds: [Round]) {
        var groups: [Int: [JSON]] = [:], last = 0
        for e in run["events"].array ?? [] {
            if let n = e["body"]["round"].int, n > 0 { last = n }
            groups[last, default: []].append(e)
        }
        let current = run["round"].int ?? 0, running = phase(run["phase"]).name == "Running"
        let members = run["members"].array ?? []
        func person(_ id: String) -> JSON? { members.first { $0.text("id") == id } }
        func named(_ id: String) -> String { person(id).map(name) ?? say("member") }
        var before: [String] = [], out: [Round] = []
        for (number, events) in groups.sorted(by: { $0.key < $1.key }) {
            var warnings: [String] = []
            for w in events.map(warning) where !w.isEmpty && !warnings.contains(w) { warnings.append(w) }
            if number == 0 {
                before = warnings
                continue
            }
            func body(_ kind: String) -> JSON { events.first { $0.text("kind") == kind }?["body"] ?? .null }
            let dispatched = body("dispatched")
            let id =
                [dispatched, body("memberBlocked"), body("roundEnded")].map { $0.text("member") }.first { !$0.isEmpty }
                ?? (number == current ? run["current"].text("member") : "")
            let who = person(id)
            var parts: [Round.Part] = []
            func add(_ label: String, _ words: String) {
                if !words.isBlank { parts.append(.init(label: say(label), words: words)) }
            }
            var task = dispatched.text("returnReason") == "TEAM_PAIR_LIMIT" ? say("round-return-task") : dispatched.text("task")
            if task.isBlank { task = number == 1 && !brief.isEmpty ? brief : who.map(role) ?? "" }
            add("round-task", safe(task))

            func join(_ words: String...) -> String { words.filter { !$0.isEmpty }.joined(separator: " · ") }
            let receipt = body("handoff")["receipt"]
            var given = (receipt["next"].array ?? []).map { join(named($0.text("to")), say($0.text("kind")), safe($0.text("task"))) }
            if given.isEmpty, let n = groups[number + 1]?.first(where: { $0.text("kind") == "dispatched" })?["body"], n.text("from") == id,
                !n.text("member").isEmpty
            {
                let kind = n.text("kind"), why = n.text("returnReason")
                given = [join(named(n.text("member")), kind.isEmpty ? "" : say(kind), why.isEmpty ? safe(n.text("task")) : error(why))]
            }
            let summary = safe(receipt.text("summary"))
            if given.isEmpty {
                add("round-result", summary)
            } else {
                add("round-handoff", (given + (summary.isEmpty ? [] : [summary])).joined(separator: "\n"))
            }
            let accepted = body("roundAccepted"), rejected = accepted["rejected"]
            add("accepted", files(accepted["files"]))
            let used = events.last { $0.text("kind") == "usage" }?["body"] ?? .null
            let counts = used["roundUsage"].isNull ? used["usage"] : used["roundUsage"]
            out.append(
                Round(
                    number: number,
                    title: tr(
                        "collab-round-title",
                        ["number": number, "name": who.map(name) ?? say("member"), "agent": who.map { client($0.text("client")) } ?? say("unknown")]),
                    active: running && number == current, parts: parts,
                    usage: counts.text("short").isEmpty ? nil : .init(short: counts.text("short"), text: counts.text("text")),
                    rejected: rejected.object == nil ? nil : files(rejected["paths"]), warnings: warnings))
        }
        return (before, out)
    }
}
