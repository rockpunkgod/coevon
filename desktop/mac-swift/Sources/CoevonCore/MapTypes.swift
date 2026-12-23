// The map as the engine exports it.

public struct MapDoc: Record {
    public var revision: String = ""
    public var excludedFunctions: [String] = []
    public var activity: ActivitySnapshot = ActivitySnapshot()
    public var plan: DispatchScope?
    public var project: String = ""
    public var summary: String = ""
    public var root: String?
    public var version: String = ""
    public var rules: String = ""
    public var repo: String = ""
    public var tool: String = ""
    public var map: String = ""
    public var start: String = ""
    public var spineNote: String = ""
    public var lanes: [Lane] = []
    public var stages: [Stage] = []
    public var modules: [Module] = []
    public var loops: [FlowRef] = []
    public var links: [FlowRef] = []
    public var exits: [ExitRef] = []
    public var history: [HistoryEntry] = []
    public var resolved: Resolved = Resolved()
    public var sources: [SourceRef]?
    public init() {}
    public init(_ json: JSON) {
        revision = json.at("revision")
        excludedFunctions = json.at("excluded_functions")
        activity = json.at("activity")
        plan = json.at("plan")
        project = json.at("project")
        summary = json.at("summary")
        root = json.at("root")
        version = json.at("version")
        rules = json.at("rules")
        repo = json.at("repo")
        tool = json.at("tool")
        map = json.at("map")
        start = json.at("start")
        spineNote = json.at("spine_note")
        lanes = json.at("lanes")
        stages = json.at("stages")
        modules = json.at("modules")
        loops = json.at("loops")
        links = json.at("links")
        exits = json.at("exits")
        history = json.at("history")
        resolved = json.at("resolved")
        sources = json.at("sources")
    }
}
public struct SourceRef: Record {
    public var name: String = ""
    public var url: String?
    public init() {}
    public init(_ json: JSON) {
        name = json.at("name")
        url = json.at("url")
    }
}
/// Where a step of a new project comes from: the repository, its step there, and the commit then.
public struct StepFrom: Record {
    public var source: String = ""
    public var step: String = ""
    public var commit: String = ""
    public init() {}
    public init(_ json: JSON) {
        source = json.at("source")
        step = json.at("step")
        commit = json.at("commit")
    }
}
/// How a step taken from another repository is used, and what to add and take out.
public struct StepPlan: Record {
    public var how: String = ""
    public var add: String = ""
    public var remove: String = ""
    public var drop: [String]?
    public init() {}
    public init(_ json: JSON) {
        how = json.at("how")
        add = json.at("add")
        remove = json.at("remove")
        drop = json.at("drop")
    }
}
public struct Lane: Record {
    public var id: String = ""
    public var label: String = ""
    public var note: String = ""
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        label = json.at("label")
        note = json.at("note")
    }
}
public struct Stage: Record {
    public var id: String = ""
    public var name: String = ""
    public var lane: String = ""
    public var main: Bool = false
    public var parallel: Bool = false
    public var handoff: String = ""
    public var handoffNote: String = ""
    public var tag: String = ""
    public var `where`: String = ""
    public var states: String = ""
    public var exit: String = ""
    public var nodes: [Step] = []
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        name = json.at("name")
        lane = json.at("lane")
        main = json.at("main")
        parallel = json.at("parallel")
        handoff = json.at("handoff")
        handoffNote = json.at("handoff_note")
        tag = json.at("tag")
        `where` = json.at("where")
        states = json.at("states")
        exit = json.at("exit")
        nodes = json.at("nodes")
    }
}
public struct Step: Record {
    public var criteria: Ordered<String> = Ordered<String>()
    public var tests: [String] = []
    public var id: String = ""
    public var title: String = ""
    public var what: String = ""
    public var state: String = ""
    public var timing: String = ""
    public var records: String = ""
    public var group: String = ""
    public var code: [String] = []
    public var anchors: [CodeAnchor]?
    public var from: StepFrom?
    public var plan: StepPlan?
    public var settings: [String] = []
    public var modules: [String] = []
    public init() {}
    public init(_ json: JSON) {
        criteria = json.at("criteria")
        tests = json.at("tests")
        id = json.at("id")
        title = json.at("title")
        what = json.at("what")
        state = json.at("state")
        timing = json.at("timing")
        records = json.at("records")
        group = json.at("group")
        code = json.at("code")
        anchors = json.at("anchors")
        from = json.at("from")
        plan = json.at("plan")
        settings = json.at("settings")
        modules = json.at("modules")
    }
}
public struct Module: Record {
    public var id: String = ""
    public var name: String = ""
    public var kind: String = ""
    public var group: String = ""
    public var what: String = ""
    public var source: String = ""
    public var code: [String] = []
    public var anchors: [CodeAnchor]?
    public var match: [String] = []
    public var via: [String] = []
    public var pins: [Ordered<JSON>] = []
    public var irq: [Ordered<JSON>] = []
    public var dma: [Ordered<JSON>] = []
    public var config: Ordered<JSON> = Ordered<JSON>()
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        name = json.at("name")
        kind = json.at("kind")
        group = json.at("group")
        what = json.at("what")
        source = json.at("source")
        code = json.at("code")
        anchors = json.at("anchors")
        match = json.at("match")
        via = json.at("via")
        pins = json.at("pins")
        irq = json.at("irq")
        dma = json.at("dma")
        config = json.at("config")
    }
}
public struct FlowRef: Record {
    public var from: String = ""
    public var to: String = ""
    public var label: String = ""
    public var evidence: String = ""
    public var certainty: String = ""
    public var source: JSON?
    public var ref: JSON?
    public var evidenceDetails: JSON?
    public init() {}
    public init(_ json: JSON) {
        from = json.at("from")
        to = json.at("to")
        label = json.at("label")
        evidence = json.at("evidence")
        certainty = json.at("certainty")
        source = json.at("source")
        ref = json.at("ref")
        evidenceDetails = json.at("evidence_details")
    }
}
public struct ExitRef: Record {
    public var from: String = ""
    public var label: String = ""
    public var note: String = ""
    public init() {}
    public init(_ json: JSON) {
        from = json.at("from")
        label = json.at("label")
        note = json.at("note")
    }
}
public struct HistoryEntry: Record {
    public var kind: String = ""
    public var agent: String = ""
    public var question: String = ""
    public var answer: String = ""
    public var options: [String] = []
    public var at: String = ""
    public var ids: [String] = []
    public var note: String = ""
    public var rev: String = ""
    public var by: String = ""
    public init() {}
    public init(_ json: JSON) {
        kind = json.at("kind")
        agent = json.at("agent")
        question = json.at("question")
        answer = json.at("answer")
        options = json.at("options")
        at = json.at("at")
        ids = json.at("ids")
        note = json.at("note")
        rev = json.at("rev")
        by = json.at("by")
    }
}
public struct CodeAnchor: Record {
    public var id: String = ""
    public var kind: String = ""
    public var file: String = ""
    public var symbol: String?
    public var language: String?
    public var signatureHash: String?
    public var bodyHash: String?
    public var hashVersion: String?
    public var lastVerifiedCommit: String?
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        kind = json.at("kind")
        file = json.at("file")
        symbol = json.at("symbol")
        language = json.at("language")
        signatureHash = json.at("signature_hash")
        bodyHash = json.at("body_hash")
        hashVersion = json.at("hash_version")
        lastVerifiedCommit = json.at("last_verified_commit")
    }
}
public struct AnchorDiagnostic: Record {
    public var ownerId: String = ""
    public var anchorId: String?
    public var status: String = ""
    public var reason: String = ""
    public var flags: [String] = []
    public var candidate: JSON?
    public var snapshot: JSON?
    public init() {}
    public init(_ json: JSON) {
        ownerId = json.at("owner_id")
        anchorId = json.at("anchor_id")
        status = json.at("status")
        reason = json.at("reason")
        flags = json.at("flags")
        candidate = json.at("candidate")
        snapshot = json.at("snapshot")
    }
}
public struct Resolved: Record {
    public var checkIncomplete: Bool = false
    public var anchors: [AnchorDiagnostic] = []
    public var links: Ordered<Ordered<LinkInfo>> = Ordered<Ordered<LinkInfo>>()
    public var edges: [Edge] = []
    public var problems: [String] = []
    public var traces: Ordered<TracePair> = Ordered<TracePair>()
    public var team: TeamInfo = TeamInfo()
    public init() {}
    public init(_ json: JSON) {
        checkIncomplete = json.at("check_incomplete")
        anchors = json.at("anchors")
        links = json.at("links")
        edges = json.at("edges")
        problems = json.at("problems")
        traces = json.at("traces")
        team = json.at("team")
    }
}
/// Who changes which code: the standing split, or the map's own "team".
public struct TeamInfo: Record {
    public var source: String = ""
    public var note: String = ""
    public var user: String = ""
    public var roles: [Role] = []
    public var owners: Ordered<[String]> = Ordered<[String]>()
    public init() {}
    public init(_ json: JSON) {
        source = json.at("source")
        note = json.at("note")
        user = json.at("user")
        roles = json.at("roles")
        owners = json.at("owners")
    }
}
public struct Role: Record {
    public var id: String = ""
    public var label: String = ""
    public var sourceLabel: String?
    public var agent: String = ""
    public var agentName: String = ""
    public var duty: String = ""
    public var brief: String = ""
    public var accepts: String = ""
    public var owns: [String] = []
    public var except: [String] = []
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        label = json.at("label")
        sourceLabel = json.at("source_label")
        agent = json.at("agent")
        agentName = json.at("agent_name")
        duty = json.at("duty")
        brief = json.at("brief")
        accepts = json.at("accepts")
        owns = json.at("owns")
        except = json.at("except")
    }
}
public struct LinkInfo: Record {
    public var how: String = ""
    public var auto: Bool = false
    public var at: String = ""
    public init() {}
    public init(_ json: JSON) {
        how = json.at("how")
        auto = json.at("auto")
        at = json.at("at")
    }
}
public struct Edge: Record {
    public var source: String = ""
    public var target: String = ""
    public var kind: String = ""
    public var label: String = ""
    public var auto: Bool = false
    public var traceOnly: Bool = false
    public var legacy: Bool = false
    public var evidence: String = ""
    public var certainty: String = ""
    public var evidenceSource: JSON?
    public var ref: JSON?
    public var evidenceDetails: JSON?
    public init() {}
    public init(_ json: JSON) {
        source = json.at("source")
        target = json.at("target")
        kind = json.at("kind")
        label = json.at("label")
        auto = json.at("auto")
        traceOnly = json.at("trace_only")
        legacy = json.at("legacy")
        evidence = json.at("evidence")
        certainty = json.at("certainty")
        evidenceSource = json.at("evidence_source")
        ref = json.at("ref")
        evidenceDetails = json.at("evidence_details")
    }
}
public struct TracePair: Record {
    public var down: Ordered<Int> = Ordered<Int>()
    public var up: Ordered<Int> = Ordered<Int>()
    public init() {}
    public init(_ json: JSON) {
        down = json.at("down")
        up = json.at("up")
    }
}
