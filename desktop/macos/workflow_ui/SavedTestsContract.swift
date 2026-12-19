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
    }
}
