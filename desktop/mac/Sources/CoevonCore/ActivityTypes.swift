// What agents have been doing on the map, as the engine tells it.

public struct StepJudgment: Record {
    public var key: String = ""
    public var result: String = ""
    public var reason: String = ""
    public init() {}
    public init(_ json: JSON) {
        key = json.at("key")
        result = json.at("result")
        reason = json.at("reason")
    }
}
public struct RosterEntry: Record {
    public var roleId: String = ""
    public var roleLabel: String = ""
    public var duty: String = ""
    public var agent: String = ""
    public var agentName: String = ""
    public var model: String = ""
    public var effort: String = ""
    public var modelText: String = ""
    public var plannedSteps: [String] = []
    public var stageKind: String = ""
    public init() {}
    public init(_ json: JSON) {
        roleId = json.at("role_id")
        roleLabel = json.at("role_label")
        duty = json.at("duty")
        agent = json.at("agent")
        agentName = json.at("agent_name")
        model = json.at("model")
        effort = json.at("effort")
        modelText = json.at("model_text")
        plannedSteps = json.at("planned_steps")
        stageKind = json.at("stage_kind")
    }
}
public struct DispatchScope: Record {
    public var steps: [String] = []
    public var allowedSteps: [String] = []
    public var files: [String] = []
    public var approvals: [String] = []
    public var approved: [ProposalItem] = []
    public var businessVersion: String?
    public var roleAgents: Ordered<String>?
    public var roster: [RosterEntry]?
    public init() {}
    public init(_ json: JSON) {
        steps = json.at("steps")
        allowedSteps = json.at("allowed_steps")
        files = json.at("files")
        approvals = json.at("approvals")
        approved = json.at("approved")
        businessVersion = json.at("business_version")
        roleAgents = json.at("role_agents")
        roster = json.at("roster")
    }
}
public struct ActivityEvent: Record {
    public var id: String = ""
    public var at: String = ""
    public var workspace: String = ""
    public var map: String = ""
    public var kind: String = ""
    public var agent: String = ""
    public var selfReport: Bool = false
    public var data: JSON = JSON.null
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        at = json.at("at")
        workspace = json.at("workspace")
        map = json.at("map")
        kind = json.at("kind")
        agent = json.at("agent")
        selfReport = json.at("self_report")
        data = json.at("data")
    }
}
public struct StepActivity: Record {
    public var status: String?
    public var claims: Ordered<String> = Ordered<String>()
    public var progress: String = ""
    public var progressAgent: String = ""
    public var progressAt: String = ""
    public var verdict: StepJudgment?
    public var judgments: Ordered<StepJudgment> = Ordered<StepJudgment>()
    public init() {}
    public init(_ json: JSON) {
        status = json.at("status")
        claims = json.at("claims")
        progress = json.at("progress")
        progressAgent = json.at("progress_agent")
        progressAt = json.at("progress_at")
        verdict = json.at("verdict")
        judgments = json.at("judgments")
    }
}
public struct AgentActivity: Record {
    public var roleId: String = ""
    public var roleLabel: String = ""
    public var duty: String = ""
    public var agent: String = ""
    public var agentName: String = ""
    public var model: String = ""
    public var effort: String = ""
    public var modelText: String = ""
    public var status: String = ""
    public var statusDetail: String = ""
    public var currentSteps: [String] = []
    public var plannedSteps: [String] = []
    public var lastProgress: String = ""
    public var progressSource: String = ""
    public var progressAt: String = ""
    public var updatedAt: String = ""
    public init() {}
    public init(_ json: JSON) {
        roleId = json.at("role_id")
        roleLabel = json.at("role_label")
        duty = json.at("duty")
        agent = json.at("agent")
        agentName = json.at("agent_name")
        model = json.at("model")
        effort = json.at("effort")
        modelText = json.at("model_text")
        status = json.at("status")
        statusDetail = json.at("status_detail")
        currentSteps = json.at("current_steps")
        plannedSteps = json.at("planned_steps")
        lastProgress = json.at("last_progress")
        progressSource = json.at("progress_source")
        progressAt = json.at("progress_at")
        updatedAt = json.at("updated_at")
    }
}
public struct TaskActivity: Record {
    public var id: String = ""
    public var repo: String = ""
    public var map: String = ""
    public var base: String = ""
    public var phase: String = ""
    public var status: String = ""
    public var claims: [String] = []
    public var changed: [String] = []
    public var plan: DispatchScope?
    public var overlay: ActivitySnapshot?
    public var agents: [AgentActivity]?
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        repo = json.at("repo")
        map = json.at("map")
        base = json.at("base")
        phase = json.at("phase")
        status = json.at("status")
        claims = json.at("claims")
        changed = json.at("changed")
        plan = json.at("plan")
        overlay = json.at("overlay")
        agents = json.at("agents")
    }
}
public struct ActivitySnapshot: Record {
    public var steps: Ordered<StepActivity> = Ordered<StepActivity>()
    public var tests: Ordered<String> = Ordered<String>()
    public var moduleEvidence: Ordered<[ActivityEvent]> = Ordered<[ActivityEvent]>()
    public var questions: [ActivityEvent] = []
    public var proposals: [ActivityEvent] = []
    public var stages: [JSON] = []
    public var judgments: [StepJudgment] = []
    public var workspaceAgents: [AgentActivity] = []
    public var tasks: [TaskActivity] = []
    public init() {}
    public init(_ json: JSON) {
        steps = json.at("steps")
        tests = json.at("tests")
        moduleEvidence = json.at("module_evidence")
        questions = json.at("questions")
        proposals = json.at("proposals")
        stages = json.at("stages")
        judgments = json.at("judgments")
        workspaceAgents = json.at("workspace_agents")
        tasks = json.at("tasks")
    }
}
public struct MapDifference: Record {
    public var anchors: [AnchorDiagnostic] = []
    public var touched: [String] = []
    public var files: [String] = []
    public var newFunctions: [String] = []
    public var outOfScope: [String] = []
    public init() {}
    public init(_ json: JSON) {
        anchors = json.at("anchors")
        touched = json.at("touched")
        files = json.at("files")
        newFunctions = json.at("new_functions")
        outOfScope = json.at("out_of_scope")
    }
}
