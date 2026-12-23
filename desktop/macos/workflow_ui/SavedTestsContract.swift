import Foundation

@main
struct SavedTestsContract {
    static func main() {
        let stages: [[String: Any]] = [
            ["id": "build", "requiredTests": [] as [String]],
            ["id": "verify", "requiredTests": ["probe"]],
            ["id": "audit", "requiredTests": ["first", "second"]],
        ]
        let cold: [String: Any] = [
            "id": "task-a", "path": "/fixture/a/work", "attempt": 1, "next": "accept",
            "suggested": "build", "receipt": false, "stamp": NSNull(), "running": NSNull(),
            "merge": NSNull(), "executionBlocked": "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED",
            "stages": stages,
        ]
        func replacing(_ key: String, _ value: Any) -> [String: Any] {
            var task = cold
            task[key] = value
            return task
        }
        func check(_ condition: @autoclosure () -> Bool, _ label: String, line: UInt = #line) {
            if !condition() { fatalError("SavedTests contract at \(line): \(label)") }
        }

        var launches = SavedTestsLaunchFence()
        check(!launches.blocksRead, "no outstanding operations")
        let expired = launches.started()
        check(launches.blocksRead, "preview could appear before the first task reply")
        launches.answered(expired, timedOut: true)
        check(launches.blocksRead, "a timed-out preview request remains unresolved")
        let refresh = launches.outstanding
        let younger = launches.started()
        launches.refreshed(refresh)
        check(launches.blocksRead && launches.outstanding == [younger],
              "refresh only resolves requests queued before its own snapshot")
        launches.answered(younger, timedOut: false)
        check(!launches.blocksRead, "definitive answer clears its own launch")

        let form = SavedTestsForm(cold)!
        check(form.snapshot == nil && form.hasReceipt == false, "read does not acquire an acceptance stamp")
        check(form.stages.map(\.id) == ["verify", "audit"], "all eligible stages, not just the suggestion")
        check(form.parameters(stage: "build") == nil && form.parameters(stage: "unplanned") == nil,
              "no stage with no required test")
        check(form.parameters(stage: "audit")?["run"] as? [String: String] == ["action": "tests", "stage": "audit"],
              "the reader sends the selected non-default stage, never the suggested stage")
        let call = form.parameters(stage: "verify")!
        let seen = call["seen"] as! [String: Any]
        let run = call["run"] as! [String: String]
        check(Set(call.keys) == ["seen", "run"] && Set(seen.keys) == ["task", "attempt"],
              "read-only exact protocol shape, no stamp or approval")
        check(seen["task"] as? String == "task-a" && seen["attempt"] as? Int == 1
              && run == ["action": "tests", "stage": "verify"], "same worktree plan and selected later stage")
        for key in ["running", "merge", "revert"] {
            check(SavedTestsForm(replacing(key, ["id": "active"])) == nil, "do not upset host \(key)")
        }
        let changedBindings: [(String, Any)] = [
            ("id", "task-b"), ("path", "/fixture/b/work"), ("attempt", 2),
            ("next", "merge"), ("stamp", "new-snapshot"), ("receipt", true),
        ]
        for (key, value) in changedBindings {
            check(SavedTestsForm(replacing(key, value)) != form, "expire old picker on changing \(key)")
        }
        let changed: [[String: Any]] = [
            ["id": "build", "requiredTests": [] as [String]],
            ["id": "verify", "requiredTests": ["replacement"]],
        ]
        check(SavedTestsForm(replacing("stages", changed)) != form, "expire old picker when evidence contract changes")
        check(SavedTestsForm(replacing("stages", changed + [changed[1]])) == nil, "ambiguous stage IDs fail closed")
        check(SavedTestsForm(replacing("attempt", 0)) == nil, "not a versioned round")
        check(form.stages.first!.recorded(in: cold).isEmpty, "ACK with no rows is never evidence")

        let first = form.stages[0]
        let current: [String: Any] = [
            "name": "probe", "status": "Out of date", "detail": "changed content", "exitCode": 5,
            "report": "/fixture/a/reports/probe.log", "command": "private-not-presented",
        ]
        let saved = replacing("tests", ["verify": [current]])
        let lines = first.recorded(in: saved).joined(separator: "\n")
        check(lines.contains("round 1, last read") && lines.contains("probe: Out of date"), "render exact status, never pass")
        check(lines.contains("Exit code: 5") && lines.contains("/fixture/a/reports/probe.log"),
              "display read-only report reference and failure code")
        check(!lines.contains("private-not-presented"), "never expose command")
        check(SavedTestsForm(saved) == form, "identical-subject host result not a new approval or stage contract")
        let invalid: [[String: [[String: Any]]]] = [
            ["build": [current]], ["verify": [current, current]], ["verify": [["name": "wrong", "status": "Passed"]]],
            ["verify": [["name": "probe"]]], ["verify": []],
        ]
        for rows in invalid {
            check(first.recorded(in: replacing("tests", rows)).isEmpty, "foreign, incomplete and duplicate evidence rejected")
        }
        check(form.stages[1].recorded(in: replacing("tests", ["audit": [
            ["name": "first", "status": "Passed"], ["name": "first", "status": "Passed"],
        ]])).isEmpty, "partial multi-test read cannot appear complete")
        print("SavedTests: independent stage, modal binding, preview gates, exact read protocol, saved-row rendering passed")
        checkScopeProjection()
    }

    private static func checkScopeProjection() {
        let task: [String: Any] = ["legacy": false, "running": NSNull(), "merged": false, "outcome": NSNull()]
        let emptyRow: [String: Any] = ["title": "Role scope", "outside": [] as [String]]
        let clean: [String: Any] = ["state": "ready", "scope": "clean", "rows": [emptyRow]]
        let failed: [String: Any] = ["state": "ready", "scope": "violated", "rows": [emptyRow]]
        let realPaths: [[String: Any]] = [
            emptyRow, ["result": "failed", "outside": ["z.txt", "outside.txt", "outside.txt"]],
        ]
        let violation: [String: Any] = ["state": "ready", "scope": "violated", "rows": realPaths]
        let initial = "\nLatest host scope check: "
        let unknown = [initial + "not verified."]
        let refresh = "Use Refresh worktrees to check again."
        func text(_ redlines: [String: Any], replacing: [String: Any] = [:], current: Bool = true) -> [String] {
            var data = task.merging(replacing) { _, fresh in fresh }
            data["redlines"] = redlines
            return HostScopeCheck.lines(in: data, isCurrent: current)
        }
        func check(_ condition: @autoclosure () -> Bool, _ failure: String, line: UInt = #line) {
            if !condition() { fatalError("AppKit scope projection at \(line): \(failure)") }
        }
        check(text(violation) == [initial + "changes outside the frozen role scope.",
                                  "  outside.txt", "  z.txt", refresh], "list each proven path once")
        check(text(clean) == [initial + "no outside-scope changes reported.", refresh],
              "ready clean read is a refreshable observation")
        check(text(failed) == [initial + "could not verify the worktree scope.", refresh],
              "scope calculation failure is not an observed violation")
        check(text(["state": "error", "scope": "violated", "rows": realPaths])
              == [initial + "could not verify the worktree scope.", refresh], "failed packet has no paths")
        for phase in ["waiting", "checking"] {
            check(text(["state": phase, "scope": "violated", "rows": realPaths])
                  == [initial + "not verified yet."], "\(phase) ignores any earlier paths")
        }
        check(text(violation, replacing: ["running": ["id": "fixture"]])
              == [initial + "waiting for the worktree to become idle."], "running precedence")
        check(text(violation, replacing: ["running": "invalid"]) == unknown, "invalid running state is not ready")
        check(text(violation, current: false) == unknown, "a previous selection cannot show its scope")
        check(text(violation, replacing: ["legacy": true]).isEmpty, "legacy ledger has no scope assertion")
        let malformed: [[String: Any]] = [
            ["state": "ready", "scope": "clean", "rows": [] as [[String: Any]]],
            ["state": "ready", "scope": "clean", "rows": [["title": "No outside array"]]],
            ["state": "ready", "scope": "clean", "rows": [["outside": "not an array"]]],
            ["state": "ready", "scope": "clean", "rows": [["outside": [17]]]],
            ["state": "ready", "scope": "clean", "rows": [["outside": [""]]]],
            ["state": "ready", "scope": "clean", "rows": realPaths],
            ["state": "ready", "scope": "unknown", "rows": [emptyRow]],
        ]
        for row in malformed {
            check(text(row) == unknown, "missing, invalid or conflicting observations cannot report clean")
        }
        for kind in ["merged", "merged_with_warning", "external_map_applied", "merge_reverted"] {
            let terminal = ["merged": false, "outcome": ["kind": kind]] as [String: Any]
            check(text(clean, replacing: terminal) == [HostScopeCheck.archive], "\(kind) describes the archive")
            check(text(violation, replacing: terminal) == unknown, "archive never displays disputed live paths")
        }
        check(text(clean, replacing: ["merged": true]) == [HostScopeCheck.archive], "merged flag is archival")
        check(text(clean, replacing: ["outcome": ["kind": "committed_only"]]) == text(clean),
              "a commit not integrated does not imply an archive")
        print("AppKit scope: ready paths, unverifiable results, selection, waiting, malformed observations and archives passed")
    }

}
