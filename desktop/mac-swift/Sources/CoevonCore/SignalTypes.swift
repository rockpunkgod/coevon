// Risks, probes and boundary tests, as the engine reports them.

public struct SignalEvent: Record {
    public var kind: String = ""
    public var key: String = ""
    public var line: Int = 0
    public init() {}
    public init(_ json: JSON) {
        kind = json.at("kind")
        key = json.at("key")
        line = json.at("line")
    }
}
public struct SignalNode: Record {
    public var id: Int = 0
    public var file: String = ""
    public var symbol: String = ""
    public var line: Int = 0
    public var steps: [String] = []
    public var events: [SignalEvent] = []
    public var hits: [Int] = []
    public var frames: [Int] = []
    public var recent: Int = 0
    public var changed: Bool = false
    public var hot: Bool = false
    public var missing: Bool = false
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        file = json.at("file")
        symbol = json.at("symbol")
        line = json.at("line")
        steps = json.at("steps")
        events = json.at("events")
        hits = json.at("hits")
        frames = json.at("frames")
        recent = json.at("recent")
        changed = json.at("changed")
        hot = json.at("hot")
        missing = json.at("missing")
    }
}
public struct SignalEdge: Record {
    public var from: Int = 0
    public var to: Int = 0
    public var kind: String = ""
    public var label: String = ""
    public var line: Int = 0
    public var target: Int = 0
    public init() {}
    public init(_ json: JSON) {
        from = json.at("from")
        to = json.at("to")
        kind = json.at("kind")
        label = json.at("label")
        line = json.at("line")
        target = json.at("target")
    }
}
public struct SignalWarning: Record {
    public var changed: String = ""
    public var missing: String = ""
    public var together: Int = 0
    public var total: Int = 0
    public init() {}
    public init(_ json: JSON) {
        changed = json.at("changed")
        missing = json.at("missing")
        together = json.at("together")
        total = json.at("total")
    }
}
public struct SignalHistory: Record {
    public var available: Bool = false
    public var limited: Bool = false
    public var sampled: Int = 0
    public var skippedBulk: Int = 0
    public var warnings: [SignalWarning] = []
    public init() {}
    public init(_ json: JSON) {
        available = json.at("available")
        limited = json.at("limited")
        sampled = json.at("sampled")
        skippedBulk = json.at("skipped_bulk")
        warnings = json.at("warnings")
    }
}
public struct SignalTrace: Record {
    public var external: Int = 0
    public var locations: [SignalLocation] = []
    public init() {}
    public init(_ json: JSON) {
        external = json.at("external")
        locations = json.at("locations")
    }
}
public struct SignalLocation: Record {
    public var file: String = ""
    public var line: Int = 0
    public var state: String = ""
    public init() {}
    public init(_ json: JSON) {
        file = json.at("file")
        line = json.at("line")
        state = json.at("state")
    }
}
public struct SignalReport: Record {
    public var revision: String = ""
    public var nodes: [SignalNode] = []
    public var edges: [SignalEdge] = []
    public var history: SignalHistory = SignalHistory()
    public var trace: SignalTrace = SignalTrace()
    public var scanned: Int = 0
    public var limited: Bool = false
    public var commits: Int?
    public var head: String?
    public init() {}
    public init(_ json: JSON) {
        revision = json.at("revision")
        nodes = json.at("nodes")
        edges = json.at("edges")
        history = json.at("history")
        trace = json.at("trace")
        scanned = json.at("scanned")
        limited = json.at("limited")
        commits = json.at("commits")
        head = json.at("head")
    }
}
public struct ProbeSample: Record {
    public var target: Int = 0
    public var order: Int = 0
    public var input: JSON = JSON.null
    public var output: JSON?
    public var exception: String?
    public init() {}
    public init(_ json: JSON) {
        target = json.at("target")
        order = json.at("order")
        input = json.at("input")
        output = json.at("output")
        exception = json.at("exception")
    }
}
public struct ProbeRun: Record {
    public var success: Bool = false
    public var limited: Bool = false
    public var cleaned: Bool = false
    public var samples: [ProbeSample] = []
    public var missing: [Int] = []
    public init() {}
    public init(_ json: JSON) {
        success = json.at("success")
        limited = json.at("limited")
        cleaned = json.at("cleaned")
        samples = json.at("samples")
        missing = json.at("missing")
    }
}
public struct BoundaryRun: Record {
    public var head: String = ""
    public var previous: String?
    public var generator: String = ""
    public var proposals: Int = 0
    public var passed: Int = 0
    public var failed: Int = 0
    public var guardFailed: Int = 0
    public var blocked: Int = 0
    public var review: Int = 0
    public var skipped: [Int] = []
    public var cases: [BoundaryCase] = []
    public var cleaned: Bool = false
    public init() {}
    public init(_ json: JSON) {
        head = json.at("head")
        previous = json.at("previous")
        generator = json.at("generator")
        proposals = json.at("proposals")
        passed = json.at("passed")
        failed = json.at("failed")
        guardFailed = json.at("guard_failed")
        blocked = json.at("blocked")
        review = json.at("review")
        skipped = json.at("skipped")
        cases = json.at("cases")
        cleaned = json.at("cleaned")
    }
}
public struct BoundaryCase: Record {
    public var target: Int = 0
    public var category: String = ""
    public var input: JSON = JSON.null
    public var expected: JSON = JSON.null
    public var actual: JSON = JSON.null
    public var basis: String = ""
    public var evidence: String?
    public var status: String = ""
    public var issue: String?
    public init() {}
    public init(_ json: JSON) {
        target = json.at("target")
        category = json.at("category")
        input = json.at("input")
        expected = json.at("expected")
        actual = json.at("actual")
        basis = json.at("basis")
        evidence = json.at("evidence")
        status = json.at("status")
        issue = json.at("issue")
    }
}
