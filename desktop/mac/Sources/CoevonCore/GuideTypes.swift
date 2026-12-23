// The feature map, as the engine found it.

public struct GuideRoute: Record {
    public var kind: String = ""
    public var path: String = ""
    public var method: String = ""
    public var file: String = ""
    public var line: Int = 0
    public init() {}
    public init(_ json: JSON) {
        kind = json.at("kind")
        path = json.at("path")
        method = json.at("method")
        file = json.at("file")
        line = json.at("line")
    }
}
public struct GuideLink: Record {
    public var from: Int = 0
    public var to: Int = 0
    public var kind: String = ""
    public var label: String = ""
    public var file: String = ""
    public var line: Int = 0
    public var targetFile: String = ""
    public var targetLine: Int = 0
    public init() {}
    public init(_ json: JSON) {
        from = json.at("from")
        to = json.at("to")
        kind = json.at("kind")
        label = json.at("label")
        file = json.at("file")
        line = json.at("line")
        targetFile = json.at("target_file")
        targetLine = json.at("target_line")
    }
}
public struct GuideCoverage: Record {
    public var parsed: Int = 0
    public var skipped: Int = 0
    public var unmatched: Int = 0
    public var limited: Bool = false
    public init() {}
    public init(_ json: JSON) {
        parsed = json.at("parsed")
        skipped = json.at("skipped")
        unmatched = json.at("unmatched")
        limited = json.at("limited")
    }
}
public struct GuideSite: Record {
    public var file: String = ""
    public var line: Int = 0
    public init() {}
    public init(_ json: JSON) {
        file = json.at("file")
        line = json.at("line")
    }
}
public struct GuideTypeMismatch: Record {
    public var field: String = ""
    public var expected: String = ""
    public var actual: String = ""
    public init() {}
    public init(_ json: JSON) {
        field = json.at("field")
        expected = json.at("expected")
        actual = json.at("actual")
    }
}
public struct GuideCheck: Record {
    public var code: String = ""
    public var subject: String = ""
    public var at: GuideSite = GuideSite()
    public var caller: String?
    public var receiver: GuideSite?
    public var handler: GuideSite?
    public var schema: GuideSite?
    public var missing: [String] = []
    public var extra: [String] = []
    public var candidates: [GuideSite] = []
    public var methods: [String] = []
    public var types: [GuideTypeMismatch] = []
    public init() {}
    public init(_ json: JSON) {
        code = json.at("code")
        subject = json.at("subject")
        at = json.at("at")
        caller = json.at("caller")
        receiver = json.at("receiver")
        handler = json.at("handler")
        schema = json.at("schema")
        missing = json.at("missing")
        extra = json.at("extra")
        candidates = json.at("candidates")
        methods = json.at("methods")
        types = json.at("types")
    }
}
public struct GuideDiagnostics: Record {
    public var passed: Int = 0
    public var errors: Int = 0
    public var review: Int = 0
    public var matchedHttp: Int = 0
    public var truncated: Bool = false
    public var entries: [GuideCheck] = []
    public var receiverMethods: Int = 0
    public var observedMethods: Int = 0
    public var unobserved: [GuideCheck] = []
    public var draftGapCount: Int = 0
    public var draftGaps: [GuideCheck] = []
    public var translationFiles: Int = 0
    public var translationMessages: Int = 0
    public init() {}
    public init(_ json: JSON) {
        passed = json.at("passed")
        errors = json.at("errors")
        review = json.at("review")
        matchedHttp = json.at("matched_http")
        truncated = json.at("truncated")
        entries = json.at("entries")
        receiverMethods = json.at("receiver_methods")
        observedMethods = json.at("observed_methods")
        unobserved = json.at("unobserved")
        draftGapCount = json.at("draft_gap_count")
        draftGaps = json.at("draft_gaps")
        translationFiles = json.at("translation_files")
        translationMessages = json.at("translation_messages")
    }
}
public struct GuideGroup: Record {
    public var id: String = ""
    public var name: String = ""
    public var ids: [String] = []
    public var files: [String] = []
    public var tests: [String] = []
    public var shared: [Int] = []
    public var routes: [GuideRoute] = []
    public var topic: String = ""
    public var affected: [Int] = []
    public var readOnlyFile: String?
    public var affectedLimited: Bool = false
    public var evidenceOnly: Bool = false
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        name = json.at("name")
        ids = json.at("ids")
        files = json.at("files")
        tests = json.at("tests")
        shared = json.at("shared")
        routes = json.at("routes")
        topic = json.at("topic")
        affected = json.at("affected")
        readOnlyFile = json.at("read_only_file")
        affectedLimited = json.at("affected_limited")
        evidenceOnly = json.at("evidence_only")
    }
}
public struct GuideDoc: Record {
    public var revision: String = ""
    public var groups: [GuideGroup] = []
    public var links: [GuideLink] = []
    public var coverage: GuideCoverage = GuideCoverage()
    public var diagnostics: GuideDiagnostics?
    public init() {}
    public init(_ json: JSON) {
        revision = json.at("revision")
        groups = json.at("groups")
        links = json.at("links")
        coverage = json.at("coverage")
        diagnostics = json.at("diagnostics")
    }
}
