// The state the background service sends, one record per scope. Its text is already filtered and worded there.

public struct Labelled: Record {
    public var tone: String = ""
    public var text: String = ""
    public init() {}
    public init(_ json: JSON) {
        tone = json.at("tone")
        text = json.at("text")
    }
}
public struct ProjectState: Record {
    public var name: String = ""
    public var map: String = ""
    public var repo: String = ""
    public var label: String = ""
    public var revision: String = ""
    public var activityRoot: String?
    public var owners: Ordered<[String]> = Ordered<[String]>()
    public var roles: Ordered<String> = Ordered<String>()
    public var mapState: ProjectMapState?
    public init() {}
    public init(_ json: JSON) {
        name = json.at("name")
        map = json.at("map")
        repo = json.at("repo")
        label = json.at("label")
        revision = json.at("revision")
        activityRoot = json.at("activity_root")
        owners = json.at("owners")
        roles = json.at("roles")
        mapState = json.at("map_state")
    }
}
public struct ExtensionsState: Record {
    public var strict: Bool = false
    public var team: Bool = false
    public init() {}
    public init(_ json: JSON) {
        strict = json.at("strict")
        team = json.at("team")
    }
}
public struct RepoGroupState: Record {
    public var name: String = ""
    public var repos: [RepoItem] = []
    public var problem: String?
    public var checkHourly: Bool = false
    public init() {}
    public init(_ json: JSON) {
        name = json.at("name")
        repos = json.at("repos")
        problem = json.at("problem")
        checkHourly = json.at("check_hourly")
    }
}
public struct RepoItem: Record {
    public var name: String = ""
    public var short: String = ""
    public var color: String = ""
    public var url: String?
    public var here: Bool = false
    public var repo: String?
    public var map: String?
    public var current: Bool = false
    public var dirty: Bool = false
    public var behind: Int = 0
    public var ahead: Int = 0
    public var alone: Bool = false
    public var busy: String?
    public var problem: String?
    public var pulled: RepoPulled?
    public var mapOnly: Bool = false
    public init() {}
    public init(_ json: JSON) {
        name = json.at("name")
        short = json.at("short")
        color = json.at("color")
        url = json.at("url")
        here = json.at("here")
        repo = json.at("repo")
        map = json.at("map")
        current = json.at("current")
        dirty = json.at("dirty")
        behind = json.at("behind")
        ahead = json.at("ahead")
        alone = json.at("alone")
        busy = json.at("busy")
        problem = json.at("problem")
        pulled = json.at("pulled")
        mapOnly = json.at("map_only")
    }
}
public struct RepoPulled: Record {
    public var from: String = ""
    public var to: String = ""
    public init() {}
    public init(_ json: JSON) {
        from = json.at("from")
        to = json.at("to")
    }
}
public struct AssemblyState: Record {
    public var state: String = ""
    public var text: String?
    public var problem: String?
    public var files: [String] = []
    public var sourcesChanged: [SourceChanged] = []
    public init() {}
    public init(_ json: JSON) {
        state = json.at("state")
        text = json.at("text")
        problem = json.at("problem")
        files = json.at("files")
        sourcesChanged = json.at("sources_changed")
    }
}
public struct TakePreviewState: Record {
    public var key: String = ""
    public var state: String = ""
    public var files: Int = 0
    public var lines: Int = 0
    public var functions: [TakeFunction] = []
    public var needs: [String] = []
    public var outside: Int = 0
    public var problem: String?
    public init() {}
    public init(_ json: JSON) {
        key = json.at("key")
        state = json.at("state")
        files = json.at("files")
        lines = json.at("lines")
        functions = json.at("functions")
        needs = json.at("needs")
        outside = json.at("outside")
        problem = json.at("problem")
    }
}
public struct TakeFunction: Record {
    public var file: String = ""
    public var name: String = ""
    public var line: Int = 0
    public var endLine: Int = 0
    public init() {}
    public init(_ json: JSON) {
        file = json.at("file")
        name = json.at("name")
        line = json.at("line")
        endLine = json.at("end_line")
    }
}
public struct SourceChanged: Record {
    public var name: String = ""
    public var files: [String] = []
    public init() {}
    public init(_ json: JSON) {
        name = json.at("name")
        files = json.at("files")
    }
}
public struct SystemMapState: Record {
    public var state: String = ""
    public var map: String?
    public var repos: Int = 0
    public var links: Int = 0
    public var maybe: Int = 0
    public var lost: Int = 0
    public var problem: String?
    public var mapOnly: [String] = []
    public init() {}
    public init(_ json: JSON) {
        state = json.at("state")
        map = json.at("map")
        repos = json.at("repos")
        links = json.at("links")
        maybe = json.at("maybe")
        lost = json.at("lost")
        problem = json.at("problem")
        mapOnly = json.at("map_only")
    }
}
public struct WorkspaceState: Record {
    public var steps: Ordered<[WorkspaceTouch]> = Ordered<[WorkspaceTouch]>()
    public var outside: [WorkspaceFile] = []
    public var files: Int = 0
    public var scope: WorkspaceScope?
    public var outOfScope: Int?
    public var problem: String?
    public var pulled: WorkspacePulled?
    public init() {}
    public init(_ json: JSON) {
        steps = json.at("steps")
        outside = json.at("outside")
        files = json.at("files")
        scope = json.at("scope")
        outOfScope = json.at("out_of_scope")
        problem = json.at("problem")
        pulled = json.at("pulled")
    }
}
public struct WorkspacePulled: Record {
    public var from: String = ""
    public var to: String = ""
    public var files: Int = 0
    public var steps: Ordered<[WorkspaceTouch]> = Ordered<[WorkspaceTouch]>()
    public var outside: Int = 0
    public init() {}
    public init(_ json: JSON) {
        from = json.at("from")
        to = json.at("to")
        files = json.at("files")
        steps = json.at("steps")
        outside = json.at("outside")
    }
}
public struct WorkspaceTouch: Record {
    public var name: String = ""
    public var file: String = ""
    public var line: Int = 0
    public var endLine: Int = 0
    public var inScope: Bool?
    public init() {}
    public init(_ json: JSON) {
        name = json.at("name")
        file = json.at("file")
        line = json.at("line")
        endLine = json.at("end_line")
        inScope = json.at("in_scope")
    }
}
public struct WorkspaceFile: Record {
    public var file: String = ""
    public var inScope: Bool?
    public init() {}
    public init(_ json: JSON) {
        file = json.at("file")
        inScope = json.at("in_scope")
    }
}
public struct WorkspaceScope: Record {
    public var label: String = ""
    public var files: Int = 0
    public var at: Int = 0
    public init() {}
    public init(_ json: JSON) {
        label = json.at("label")
        files = json.at("files")
        at = json.at("at")
    }
}
public struct RecentMap: Record {
    public var map: String = ""
    public var repo: String?
    public var label: String = ""
    public init() {}
    public init(_ json: JSON) {
        map = json.at("map")
        repo = json.at("repo")
        label = json.at("label")
    }
}
public struct ProjectMapState: Record {
    public var steps: Int = 0
    public var empty: Bool = false
    public var problems: Int = 0
    public var pending: String?
    public var draft: DraftInfo?
    public var fromCode: Bool = false
    public var overview: Ordered<[String]>?
    public var checkIncomplete: Bool = false
    public init() {}
    public init(_ json: JSON) {
        steps = json.at("steps")
        empty = json.at("empty")
        problems = json.at("problems")
        pending = json.at("pending")
        draft = json.at("draft")
        fromCode = json.at("from_code")
        overview = json.at("overview")
        checkIncomplete = json.at("check_incomplete")
    }
}
public struct DraftInfo: Record {
    public var unreviewed: [String] = []
    public var coverage: DraftCoverage?
    public init() {}
    public init(_ json: JSON) {
        unreviewed = json.at("unreviewed")
        coverage = json.at("coverage")
    }
}
public struct DraftCoverage: Record {
    public var files: Int = 0
    public var covered: Int = 0
    public var anchored: Int = 0
    public var left: [DraftLeft] = []
    public var aside: [DraftAside] = []
    public var leftDirs: Int = 0
    public var unreadable: [String] = []
    public var indexed: Int?
    public var viaCalls: Int = 0
    public var withoutFunctions: [String] = []
    public var unreached: [String] = []
    public init() {}
    public init(_ json: JSON) {
        files = json.at("files")
        covered = json.at("covered")
        anchored = json.at("anchored")
        left = json.at("left")
        aside = json.at("aside")
        leftDirs = json.at("left_dirs")
        unreadable = json.at("unreadable")
        indexed = json.at("indexed")
        viaCalls = json.at("via_calls")
        withoutFunctions = json.at("without_functions")
        unreached = json.at("unreached")
    }
}
public struct DraftLeft: Record {
    public var dir: String = ""
    public var files: Int = 0
    public init() {}
    public init(_ json: JSON) {
        dir = json.at("dir")
        files = json.at("files")
    }
}
public struct DraftAside: Record {
    public var why: String = ""
    public var files: Int = 0
    public init() {}
    public init(_ json: JSON) {
        why = json.at("why")
        files = json.at("files")
    }
}
public struct CreatingState: Record {
    public var asked: Int = 0
    public var state: String = ""
    public var problem: String?
    public var seconds: Double?
    public var summary: CreatingSummary?
    public var stage: String?
    public var retry: Bool = false
    public var opened: Bool = false
    public var name: String?
    public var started: Int = 0
    public var aside: Bool = false
    public var map: String?
    public var repo: String?
    public var source: String?
    public init() {}
    public init(_ json: JSON) {
        asked = json.at("asked")
        state = json.at("state")
        problem = json.at("problem")
        seconds = json.at("seconds")
        summary = json.at("summary")
        stage = json.at("stage")
        retry = json.at("retry")
        opened = json.at("opened")
        name = json.at("name")
        started = json.at("started")
        aside = json.at("aside")
        map = json.at("map")
        repo = json.at("repo")
        source = json.at("source")
    }
}
public struct CreatingSummary: Record {
    public var stages: Int = 0
    public var steps: Int = 0
    public var files: Int = 0
    public var covered: Int = 0
    public var overview: Bool = false
    public init() {}
    public init(_ json: JSON) {
        stages = json.at("stages")
        steps = json.at("steps")
        files = json.at("files")
        covered = json.at("covered")
        overview = json.at("overview")
    }
}
public struct MapUpdateState: Record {
    public var items: [MapUpdateItem] = []
    public var problem: String?
    public init() {}
    public init(_ json: JSON) {
        items = json.at("items")
        problem = json.at("problem")
    }
}
public struct MapUpdateItem: Record {
    public var key: String = ""
    public var kind: String = ""
    public var title: String = ""
    public var before: [String] = []
    public var after: [String] = []
    public var refused: String?
    public init() {}
    public init(_ json: JSON) {
        key = json.at("key")
        kind = json.at("kind")
        title = json.at("title")
        before = json.at("before")
        after = json.at("after")
        refused = json.at("refused")
    }
}
public struct RepoState: Record {
    public var tone: String = ""
    public var text: String = ""
    public var hint: String = ""
    public var checkedAt: Int?
    public var checking: Bool = false
    public init() {}
    public init(_ json: JSON) {
        tone = json.at("tone")
        text = json.at("text")
        hint = json.at("hint")
        checkedAt = json.at("checked_at")
        checking = json.at("checking")
    }
}
public struct TodoWork: Record {
    public var writesMap: Bool = false
    public var files: String = ""
    public init() {}
    public init(_ json: JSON) {
        writesMap = json.at("writes_map")
        files = json.at("files")
    }
}
public struct MapTodo: Record {
    public var kind: String = ""
    public var title: String = ""
    public var steps: [String] = []
    public init() {}
    public init(_ json: JSON) {
        kind = json.at("kind")
        title = json.at("title")
        steps = json.at("steps")
    }
}
public struct TodoItem: Record {
    public var key: String = ""
    public var step: String = ""
    public var title: String?
    public var checked: Bool = false
    public var note: String = ""
    public var roles: [String] = []
    public var targets: [String] = []
    public var work: TodoWork?
    public var basket: Basket?
    public var editable: Bool = false
    public var map: MapTodo?
    public init() {}
    public init(_ json: JSON) {
        key = json.at("key")
        step = json.at("step")
        title = json.at("title")
        checked = json.at("checked")
        note = json.at("note")
        roles = json.at("roles")
        targets = json.at("targets")
        work = json.at("work")
        basket = json.at("basket")
        editable = json.at("editable")
        map = json.at("map")
    }
}
public struct RoleSplit: Record {
    public var role: String = ""
    public var steps: [String] = []
    public init() {}
    public init(_ json: JSON) {
        role = json.at("role")
        steps = json.at("steps")
    }
}
public struct TodoState: Record {
    public var items: [TodoItem] = []
    public var selected: Int = 0
    public var split: [RoleSplit] = []
    public var unowned: [String] = []
    public var preparing: Bool = false
    public init() {}
    public init(_ json: JSON) {
        items = json.at("items")
        selected = json.at("selected")
        split = json.at("split")
        unowned = json.at("unowned")
        preparing = json.at("preparing")
    }
}
public struct RoleSetting: Record {
    public var provider: String = ""
    public var model: String = ""
    public var effort: String = ""
    public var reviewer: String = ""
    public var reviewAgent: String = ""
    public var reviewModel: String = ""
    public var reviewEffort: String = ""
    public init() {}
    public init(_ json: JSON) {
        provider = json.at("provider")
        model = json.at("model")
        effort = json.at("effort")
        reviewer = json.at("reviewer")
        reviewAgent = json.at("review_agent")
        reviewModel = json.at("review_model")
        reviewEffort = json.at("review_effort")
    }
}
public struct ReviewerChoice: Record {
    public var provider: String = ""
    public var model: String = ""
    public var effort: String = ""
    public init() {}
    public init(_ json: JSON) {
        provider = json.at("provider")
        model = json.at("model")
        effort = json.at("effort")
    }
}
public struct ReviewEntry: Record {
    public var step: String = ""
    public var note: String = ""
    public init() {}
    public init(_ json: JSON) {
        step = json.at("step")
        note = json.at("note")
    }
}
public struct RunLimits: Record {
    public var actions: Int?
    public var minutes: Int?
    public init() {}
    public init(_ json: JSON) {
        actions = json.at("actions")
        minutes = json.at("minutes")
    }
}
public struct UsageView: Record {
    public var actions: Int = 0
    public var seconds: Int = 0
    public var text: String = ""
    public var calls: Int?
    public var inputTokens: Int?
    public var outputTokens: Int?
    public var cachedTokens: Int?
    public var short: String?
    public init() {}
    public init(_ json: JSON) {
        actions = json.at("actions")
        seconds = json.at("seconds")
        text = json.at("text")
        calls = json.at("calls")
        inputTokens = json.at("input_tokens")
        outputTokens = json.at("output_tokens")
        cachedTokens = json.at("cached_tokens")
        short = json.at("short")
    }
}
public struct ReviewRole: Record {
    public var id: String = ""
    public var name: String = ""
    public var steps: [String] = []
    public var files: [String] = []
    public var candidates: [String] = []
    public var dependsOn: [String] = []
    public var tests: [String] = []
    public var setting: RoleSetting = RoleSetting()
    public var prompt: String = ""
    public var reviewer: ReviewerChoice = ReviewerChoice()
    public var limits: [Labelled] = []
    public var acceptance: [AcceptanceItemView] = []
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        name = json.at("name")
        steps = json.at("steps")
        files = json.at("files")
        candidates = json.at("candidates")
        dependsOn = json.at("depends_on")
        tests = json.at("tests")
        setting = json.at("setting")
        prompt = json.at("prompt")
        reviewer = json.at("reviewer")
        limits = json.at("limits")
        acceptance = json.at("acceptance")
    }
}
public struct CheckLine: Record {
    public var text: String = ""
    public var detail: String?
    public init() {}
    public init(_ json: JSON) {
        text = json.at("text")
        detail = json.at("detail")
    }
}
public struct ReviewState: Record {
    public var branch: String = ""
    public var base: String = ""
    public var mapRevision: String = ""
    public var revision: String = ""
    public var entries: [ReviewEntry] = []
    public var roles: [ReviewRole] = []
    public var ready: Bool = false
    public var busy: Bool = false
    public var passed: Bool = false
    public var problems: [String] = []
    public var results: [CheckLine] = []
    public var limits: RunLimits?
    public var models: Ordered<[String]> = Ordered<[String]>()
    public var trial: Bool = false
    public var trialGroups: [String] = []
    public init() {}
    public init(_ json: JSON) {
        branch = json.at("branch")
        base = json.at("base")
        mapRevision = json.at("map_revision")
        revision = json.at("revision")
        entries = json.at("entries")
        roles = json.at("roles")
        ready = json.at("ready")
        busy = json.at("busy")
        passed = json.at("passed")
        problems = json.at("problems")
        results = json.at("results")
        limits = json.at("limits")
        models = json.at("models")
        trial = json.at("trial")
        trialGroups = json.at("trial_groups")
    }
}
public struct RunningTask: Record {
    public var id: String = ""
    public var label: String = ""
    public var stage: String?
    public var startedAt: Int = 0
    public var current: String?
    public var stopping: Bool = false
    public var stoppable: Bool = false
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        label = json.at("label")
        stage = json.at("stage")
        startedAt = json.at("started_at")
        current = json.at("current")
        stopping = json.at("stopping")
        stoppable = json.at("stoppable")
    }
}
public struct RunningState: Record {
    public var tasks: [RunningTask] = []
    public var steps: [String] = []
    public init() {}
    public init(_ json: JSON) {
        tasks = json.at("tasks")
        steps = json.at("steps")
    }
}
public struct RequirementRef: Record {
    public var goal: String = ""
    public var version: Int = 0
    public init() {}
    public init(_ json: JSON) {
        goal = json.at("goal")
        version = json.at("version")
    }
}
public struct TaskRequirement: Record {
    public var goal: String = ""
    public var version: Int = 0
    public var items: [String] = []
    public init() {}
    public init(_ json: JSON) {
        goal = json.at("goal")
        version = json.at("version")
        items = json.at("items")
    }
}
public struct RequirementStatus: Record {
    public var state: String = ""
    public var text: String = ""
    public var tone: String = ""
    public var total: Int = 0
    public var version: Int = 0
    public var passed: Int?
    public init() {}
    public init(_ json: JSON) {
        state = json.at("state")
        text = json.at("text")
        tone = json.at("tone")
        total = json.at("total")
        version = json.at("version")
        passed = json.at("passed")
    }
}
public struct RequirementStep: Record {
    public var requirement: String = ""
    public var state: String = ""
    public var text: String = ""
    public var tone: String = ""
    public var goal: String = ""
    public var more: Int = 0
    public init() {}
    public init(_ json: JSON) {
        requirement = json.at("requirement")
        state = json.at("state")
        text = json.at("text")
        tone = json.at("tone")
        goal = json.at("goal")
        more = json.at("more")
    }
}
public struct RequirementTask: Record {
    public var task: String = ""
    public var version: Int = 0
    public var state: String = ""
    public var tone: String = ""
    public var title: String?
    public var next: String?
    public init() {}
    public init(_ json: JSON) {
        task = json.at("task")
        version = json.at("version")
        state = json.at("state")
        tone = json.at("tone")
        title = json.at("title")
        next = json.at("next")
    }
}
public struct RequirementView: Record {
    public var id: String = ""
    public var goal: String = ""
    public var version: Int = 0
    public var acceptance: [String] = []
    public var steps: [String] = []
    public var tasks: [RequirementTask] = []
    public var status: RequirementStatus?
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        goal = json.at("goal")
        version = json.at("version")
        acceptance = json.at("acceptance")
        steps = json.at("steps")
        tasks = json.at("tasks")
        status = json.at("status")
    }
}
public struct RequirementsState: Record {
    public var items: [RequirementView] = []
    public var steps: Ordered<RequirementStep> = Ordered<RequirementStep>()
    public init() {}
    public init(_ json: JSON) {
        items = json.at("items")
        steps = json.at("steps")
    }
}
public struct DecisionTarget: Record {
    public var page: String = ""
    public var task: String?
    public var stage: String?
    public var question: String?
    public var proposal: String?
    public init() {}
    public init(_ json: JSON) {
        page = json.at("page")
        task = json.at("task")
        stage = json.at("stage")
        question = json.at("question")
        proposal = json.at("proposal")
    }
}
public struct DecisionItem: Record {
    public var key: String = ""
    public var kind: String = ""
    public var title: String = ""
    public var why: String = ""
    public var steps: [String] = []
    public var tone: String = ""
    public var since: String = ""
    public var target: DecisionTarget = DecisionTarget()
    public init() {}
    public init(_ json: JSON) {
        key = json.at("key")
        kind = json.at("kind")
        title = json.at("title")
        why = json.at("why")
        steps = json.at("steps")
        tone = json.at("tone")
        since = json.at("since")
        target = json.at("target")
    }
}
public struct DecisionsState: Record {
    public var items: [DecisionItem] = []
    public init() {}
    public init(_ json: JSON) {
        items = json.at("items")
    }
}
public struct TaskCard: Record {
    public var id: String = ""
    public var group: String = ""
    public var attempt: Int?
    public var phase: String?
    public var tone: String?
    public var title: String?
    public var requirements: [RequirementRef] = []
    public var canUndo: Bool = false
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        group = json.at("group")
        attempt = json.at("attempt")
        phase = json.at("phase")
        tone = json.at("tone")
        title = json.at("title")
        requirements = json.at("requirements")
        canUndo = json.at("can_undo")
    }
}
public struct StepTask: Record {
    public var task: String = ""
    public var state: String = ""
    public var tone: String = ""
    public init() {}
    public init(_ json: JSON) {
        task = json.at("task")
        state = json.at("state")
        tone = json.at("tone")
    }
}
public struct TasksState: Record {
    public var error: String?
    public var cards: [TaskCard] = []
    public var steps: Ordered<[StepTask]> = Ordered<[StepTask]>()
    public var warnings: [String] = []
    public init() {}
    public init(_ json: JSON) {
        error = json.at("error")
        cards = json.at("cards")
        steps = json.at("steps")
        warnings = json.at("warnings")
    }
}
public struct Guidance: Record {
    public var tone: String = ""
    public var title: String = ""
    public var hint: String = ""
    public init() {}
    public init(_ json: JSON) {
        tone = json.at("tone")
        title = json.at("title")
        hint = json.at("hint")
    }
}
public struct DeliveryView: Record {
    public var note: String = ""
    public var files: [String] = []
    public var snapshot: String = ""
    public var hasDiff: Bool = false
    public init() {}
    public init(_ json: JSON) {
        note = json.at("note")
        files = json.at("files")
        snapshot = json.at("snapshot")
        hasDiff = json.at("has_diff")
    }
}
public struct StageReviewView: Record {
    public var passed: Bool = false
    public var reviewer: String = ""
    public var attempt: Int = 0
    public var evidence: String = ""
    public var snapshot: String = ""
    public init() {}
    public init(_ json: JSON) {
        passed = json.at("passed")
        reviewer = json.at("reviewer")
        attempt = json.at("attempt")
        evidence = json.at("evidence")
        snapshot = json.at("snapshot")
    }
}
public struct ItemStageVerdict: Record {
    public var stage: String = ""
    public var role: String = ""
    public var verdict: String = ""
    public var reason: String = ""
    public init() {}
    public init(_ json: JSON) {
        stage = json.at("stage")
        role = json.at("role")
        verdict = json.at("verdict")
        reason = json.at("reason")
    }
}
public struct AcceptanceRow: Record {
    public var key: String = ""
    public var text: String = ""
    public var status: String = ""
    public var stages: [ItemStageVerdict] = []
    public init() {}
    public init(_ json: JSON) {
        key = json.at("key")
        text = json.at("text")
        status = json.at("status")
        stages = json.at("stages")
    }
}
public struct AcceptanceView: Record {
    public var applies: Bool = false
    public var rows: [AcceptanceRow] = []
    public var proof: AcceptanceProof?
    public init() {}
    public init(_ json: JSON) {
        applies = json.at("applies")
        rows = json.at("rows")
        proof = json.at("proof")
    }
}
public struct AcceptanceProof: Record {
    public var revision: String = ""
    public var snapshot: String = ""
    public init() {}
    public init(_ json: JSON) {
        revision = json.at("revision")
        snapshot = json.at("snapshot")
    }
}
public struct StepsCompare: Record {
    public var pending: Bool = false
    public var planned: [String] = []
    public var touched: [String] = []
    public var extra: [String] = []
    public init() {}
    public init(_ json: JSON) {
        pending = json.at("pending")
        planned = json.at("planned")
        touched = json.at("touched")
        extra = json.at("extra")
    }
}
public struct AcceptanceItemView: Record {
    public var key: String = ""
    public var text: String = ""
    public var verdict: String?
    public var reason: String?
    public init() {}
    public init(_ json: JSON) {
        key = json.at("key")
        text = json.at("text")
        verdict = json.at("verdict")
        reason = json.at("reason")
    }
}
public struct StageView: Record {
    public var id: String = ""
    public var role: String = ""
    public var provider: String = ""
    public var model: String = ""
    public var effort: String = ""
    public var reviewer: String = ""
    public var reviewProvider: String?
    public var state: String = ""
    public var tone: String = ""
    public var steps: [String] = []
    public var files: [String] = []
    public var dependsOn: [String] = []
    public var requiredTests: [String] = []
    public var guidance: Guidance = Guidance()
    public var startBlocked: String?
    public var expected: String?
    public var delivery: DeliveryView?
    public var review: StageReviewView?
    public var acceptance: [AcceptanceItemView] = []
    public var usage: UsageView?
    public var limits: RunLimits?
    public var reviewModel: String?
    public var reviewEffort: String?
    public var projectTestCount: Int?
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        role = json.at("role")
        provider = json.at("provider")
        model = json.at("model")
        effort = json.at("effort")
        reviewer = json.at("reviewer")
        reviewProvider = json.at("review_provider")
        state = json.at("state")
        tone = json.at("tone")
        steps = json.at("steps")
        files = json.at("files")
        dependsOn = json.at("depends_on")
        requiredTests = json.at("required_tests")
        guidance = json.at("guidance")
        startBlocked = json.at("start_blocked")
        expected = json.at("expected")
        delivery = json.at("delivery")
        review = json.at("review")
        acceptance = json.at("acceptance")
        usage = json.at("usage")
        limits = json.at("limits")
        reviewModel = json.at("review_model")
        reviewEffort = json.at("review_effort")
        projectTestCount = json.at("project_test_count")
    }
}
public struct OutcomeView: Record {
    public var text: String = ""
    public var tone: String = ""
    public var kind: String = ""
    public var commit: String?
    public var reason: String?
    public init() {}
    public init(_ json: JSON) {
        text = json.at("text")
        tone = json.at("tone")
        kind = json.at("kind")
        commit = json.at("commit")
        reason = json.at("reason")
    }
}
public struct RedlineRow: Record {
    public var title: String = ""
    public var result: String = ""
    public var tone: String = ""
    public var detail: String = ""
    public var test: String?
    public var outside: [String] = []
    public init() {}
    public init(_ json: JSON) {
        title = json.at("title")
        result = json.at("result")
        tone = json.at("tone")
        detail = json.at("detail")
        test = json.at("test")
        outside = json.at("outside")
    }
}
public struct RedlineView: Record {
    public var state: String = ""
    public var error: String?
    public var rows: [RedlineRow] = []
    public var passed: Int = 0
    public var total: Int = 0
    public var scope: String?
    public init() {}
    public init(_ json: JSON) {
        state = json.at("state")
        error = json.at("error")
        rows = json.at("rows")
        passed = json.at("passed")
        total = json.at("total")
        scope = json.at("scope")
    }
}
public struct LogRow: Record {
    public var seq: Int = 0
    public var icon: String = ""
    public var title: String = ""
    public var detail: String?
    public var code: Bool = false
    public var files: [String] = []
    public var moreFiles: Int = 0
    public var outcome: Labelled?
    public var live: Bool = false
    public var time: String = ""
    public var fullTime: String = ""
    public var source: LogSource = LogSource()
    public var facts: String = ""
    public var kind: String = ""
    public var payload: String = ""
    public var payloadCut: Bool = false
    public var at: String?
    public init() {}
    public init(_ json: JSON) {
        seq = json.at("seq")
        icon = json.at("icon")
        title = json.at("title")
        detail = json.at("detail")
        code = json.at("code")
        files = json.at("files")
        moreFiles = json.at("more_files")
        outcome = json.at("outcome")
        live = json.at("live")
        time = json.at("time")
        fullTime = json.at("full_time")
        source = json.at("source")
        facts = json.at("facts")
        kind = json.at("kind")
        payload = json.at("payload")
        payloadCut = json.at("payload_cut")
        at = json.at("at")
    }
}
public struct LogSource: Record {
    public var text: String = ""
    public var tone: String = ""
    public var hint: String = ""
    public init() {}
    public init(_ json: JSON) {
        text = json.at("text")
        tone = json.at("tone")
        hint = json.at("hint")
    }
}
public struct LogView: Record {
    public var rows: [LogRow] = []
    public var newer: Bool = false
    public var older: Bool = false
    public var page: Int = 0
    public var pages: Int = 0
    public init() {}
    public init(_ json: JSON) {
        rows = json.at("rows")
        newer = json.at("newer")
        older = json.at("older")
        page = json.at("page")
        pages = json.at("pages")
    }
}
public struct TestView: Record {
    public var name: String = ""
    public var status: String = ""
    public var detail: String = ""
    public var exitCode: Int?
    public var report: String?
    public var hasCommand: Bool = false
    public var commandHidden: Bool = false
    public var command: String?
    public var tone: String = ""
    public var builtIn: Bool = false
    public init() {}
    public init(_ json: JSON) {
        name = json.at("name")
        status = json.at("status")
        detail = json.at("detail")
        exitCode = json.at("exit_code")
        report = json.at("report")
        hasCommand = json.at("has_command")
        commandHidden = json.at("command_hidden")
        command = json.at("command")
        tone = json.at("tone")
        builtIn = json.at("built_in")
    }
}
public struct ExternalMap: Record {
    public var target: String = ""
    public var diff: String = ""
    public var truncated: Bool = false
    public init() {}
    public init(_ json: JSON) {
        target = json.at("target")
        diff = json.at("diff")
        truncated = json.at("truncated")
    }
}
public struct MergeView: Record {
    public var target: String = ""
    public var attempt: Int = 0
    public var base: String = ""
    public var snapshot: String = ""
    public var files: [String] = []
    public var external: ExternalMap?
    public init() {}
    public init(_ json: JSON) {
        target = json.at("target")
        attempt = json.at("attempt")
        base = json.at("base")
        snapshot = json.at("snapshot")
        files = json.at("files")
        external = json.at("external")
    }
}
public struct RevertCommit: Record {
    public var subject: String = ""
    public var when: String = ""
    public init() {}
    public init(_ json: JSON) {
        subject = json.at("subject")
        when = json.at("when")
    }
}
public struct RevertConflict: Record {
    public var file: String = ""
    public var commits: [RevertCommit] = []
    public init() {}
    public init(_ json: JSON) {
        file = json.at("file")
        commits = json.at("commits")
    }
}
public struct RevertView: Record {
    public var ready: Bool = false
    public var target: String = ""
    public var files: [String] = []
    public var external: Bool = false
    public var conflicts: [RevertConflict] = []
    public var message: String = ""
    public var why: String = ""
    public var form: String?
    public init() {}
    public init(_ json: JSON) {
        ready = json.at("ready")
        target = json.at("target")
        files = json.at("files")
        external = json.at("external")
        conflicts = json.at("conflicts")
        message = json.at("message")
        why = json.at("why")
        form = json.at("form")
    }
}
public struct ChangesView: Record {
    public var files: [String] = []
    public var diff: String = ""
    public var truncated: Bool = false
    public init() {}
    public init(_ json: JSON) {
        files = json.at("files")
        diff = json.at("diff")
        truncated = json.at("truncated")
    }
}
public struct TaskState: Record {
    public var id: String = ""
    public var path: String = ""
    public var base: String = ""
    public var attempt: Int = 0
    public var phase: String?
    public var tone: String?
    public var running: RunningTask?
    public var stamp: String?
    public var changes: ChangesView?
    public var legacy: Bool = false
    public var planBase: String?
    public var next: String?
    public var suggested: String?
    public var stages: [StageView] = []
    public var reviewBlocked: String?
    public var acceptBlocked: String?
    public var receipt: Bool = false
    public var merged: Bool = false
    public var outcome: OutcomeView?
    public var redlines: RedlineView?
    public var log: LogView?
    public var tests: Ordered<[TestView]> = Ordered<[TestView]>()
    public var merge: MergeView?
    public var title: String?
    public var requirements: [TaskRequirement] = []
    public var acceptance: AcceptanceView?
    public var compare: StepsCompare?
    public var usage: UsageView?
    public var revert: RevertView?
    public var canPrepareRevert: Bool = false
    public var trialGoal: String?
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        path = json.at("path")
        base = json.at("base")
        attempt = json.at("attempt")
        phase = json.at("phase")
        tone = json.at("tone")
        running = json.at("running")
        stamp = json.at("stamp")
        changes = json.at("changes")
        legacy = json.at("legacy")
        planBase = json.at("plan_base")
        next = json.at("next")
        suggested = json.at("suggested")
        stages = json.at("stages")
        reviewBlocked = json.at("review_blocked")
        acceptBlocked = json.at("accept_blocked")
        receipt = json.at("receipt")
        merged = json.at("merged")
        outcome = json.at("outcome")
        redlines = json.at("redlines")
        log = json.at("log")
        tests = json.at("tests")
        merge = json.at("merge")
        title = json.at("title")
        requirements = json.at("requirements")
        acceptance = json.at("acceptance")
        compare = json.at("compare")
        usage = json.at("usage")
        revert = json.at("revert")
        canPrepareRevert = json.at("can_prepare_revert")
        trialGoal = json.at("trial_goal")
    }
}
public struct TaskInfoState: Record {
    public var title: String = ""
    public var text: String = ""
    public var busy: Bool = false
    public init() {}
    public init(_ json: JSON) {
        title = json.at("title")
        text = json.at("text")
        busy = json.at("busy")
    }
}
public struct DiffLine: Record {
    public var added: Bool = false
    public var text: String = ""
    public init() {}
    public init(_ json: JSON) {
        added = json.at("added")
        text = json.at("text")
    }
}
public struct PlanWork: Record {
    public var title: String = ""
    public var detail: String = ""
    public var role: String = ""
    public var targets: [String] = []
    public var writesMap: Bool = false
    public var files: [String] = []
    public init() {}
    public init(_ json: JSON) {
        title = json.at("title")
        detail = json.at("detail")
        role = json.at("role")
        targets = json.at("targets")
        writesMap = json.at("writes_map")
        files = json.at("files")
    }
}
public struct PlanView: Record {
    public var goal: String = ""
    public var journey: [String] = []
    public var acceptance: [String] = []
    public var alternatives: [String] = []
    public var work: [PlanWork] = []
    public init() {}
    public init(_ json: JSON) {
        goal = json.at("goal")
        journey = json.at("journey")
        acceptance = json.at("acceptance")
        alternatives = json.at("alternatives")
        work = json.at("work")
    }
}
public struct ChatTurn: Record {
    public var index: Int = 0
    public var mode: String = ""
    public var modeName: String = ""
    public var user: String = ""
    public var response: String = ""
    public var provider: String = ""
    public var requested: String = ""
    public var actual: String = ""
    public var effort: String = ""
    public var failed: Bool = false
    public var proposal: Bool = false
    public var current: Bool = false
    public var version: Int = 0
    public var steps: [String] = []
    public var files: [String] = []
    public var evidence: [String] = []
    public var diff: [DiffLine]?
    public var plan: PlanView?
    public var requirement: String?
    public var usage: UsageView?
    public init() {}
    public init(_ json: JSON) {
        index = json.at("index")
        mode = json.at("mode")
        modeName = json.at("mode_name")
        user = json.at("user")
        response = json.at("response")
        provider = json.at("provider")
        requested = json.at("requested")
        actual = json.at("actual")
        effort = json.at("effort")
        failed = json.at("failed")
        proposal = json.at("proposal")
        current = json.at("current")
        version = json.at("version")
        steps = json.at("steps")
        files = json.at("files")
        evidence = json.at("evidence")
        diff = json.at("diff")
        plan = json.at("plan")
        requirement = json.at("requirement")
        usage = json.at("usage")
    }
}
public struct LiveTurn: Record {
    public var user: String = ""
    public var mode: String = ""
    public var provider: String = ""
    public var requested: String = ""
    public var actual: String = ""
    public var response: String = ""
    public var now: String = ""
    public var startedAt: Int = 0
    public var stopping: Bool = false
    public init() {}
    public init(_ json: JSON) {
        user = json.at("user")
        mode = json.at("mode")
        provider = json.at("provider")
        requested = json.at("requested")
        actual = json.at("actual")
        response = json.at("response")
        now = json.at("now")
        startedAt = json.at("started_at")
        stopping = json.at("stopping")
    }
}
public struct ContextItem: Record {
    public var kind: String = ""
    public var label: String = ""
    public var bytes: Int = 0
    public var secret: Bool = false
    public init() {}
    public init(_ json: JSON) {
        kind = json.at("kind")
        label = json.at("label")
        bytes = json.at("bytes")
        secret = json.at("secret")
    }
}
public struct ContextPreview: Record {
    public var items: [ContextItem] = []
    public var total: Int = 0
    public var limit: Int = 0
    public var access: String = ""
    public var problem: String?
    public init() {}
    public init(_ json: JSON) {
        items = json.at("items")
        total = json.at("total")
        limit = json.at("limit")
        access = json.at("access")
        problem = json.at("problem")
    }
}
public struct ChatState: Record {
    public var mode: String = ""
    public var history: Bool = false
    public var provider: String = ""
    public var providerName: String = ""
    public var model: String = ""
    public var effort: String = ""
    public var models: [String] = []
    public var efforts: [String] = []
    public var catalog: String = ""
    public var catalogBusy: Bool = false
    public var draft: String = ""
    public var steps: [String] = []
    public var files: [String] = []
    public var feedbackTo: Int?
    public var page: Int = 0
    public var pages: Int = 0
    public var turns: [ChatTurn] = []
    public var live: LiveTurn?
    public var context: ContextPreview?
    public init() {}
    public init(_ json: JSON) {
        mode = json.at("mode")
        history = json.at("history")
        provider = json.at("provider")
        providerName = json.at("provider_name")
        model = json.at("model")
        effort = json.at("effort")
        models = json.at("models")
        efforts = json.at("efforts")
        catalog = json.at("catalog")
        catalogBusy = json.at("catalog_busy")
        draft = json.at("draft")
        steps = json.at("steps")
        files = json.at("files")
        feedbackTo = json.at("feedback_to")
        page = json.at("page")
        pages = json.at("pages")
        turns = json.at("turns")
        live = json.at("live")
        context = json.at("context")
    }
}
public struct NamedStep: Record {
    public var id: String = ""
    public var title: String = ""
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        title = json.at("title")
    }
}
public struct ActivityDiagnostic: Record {
    public var text: String = ""
    public var raw: String?
    public init() {}
    public init(_ json: JSON) {
        text = json.at("text")
        raw = json.at("raw")
    }
}
public struct ActivityState: Record {
    public var task: Bool = false
    public var map: String = ""
    public var note: String = ""
    public var busy: Bool = false
    public var readOnly: String?
    public var questions: JSON = JSON.null
    public var proposals: JSON = JSON.null
    public var functions: [String]?
    public var diagnostics: [ActivityDiagnostic] = []
    public var steps: [NamedStep] = []
    public init() {}
    public init(_ json: JSON) {
        task = json.at("task")
        map = json.at("map")
        note = json.at("note")
        busy = json.at("busy")
        readOnly = json.at("read_only")
        questions = json.at("questions")
        proposals = json.at("proposals")
        functions = json.at("functions")
        diagnostics = json.at("diagnostics")
        steps = json.at("steps")
    }
}
public struct ProjectRole: Record {
    public var id: String = ""
    public var name: String = ""
    public var duty: String?
    public var value: RoleSetting = RoleSetting()
    public var `default`: RoleSetting = RoleSetting()
    public init() {}
    public init(_ json: JSON) {
        id = json.at("id")
        name = json.at("name")
        duty = json.at("duty")
        value = json.at("value")
        `default` = json.at("default")
    }
}
public struct RolesView: Record {
    public var roles: [ProjectRole] = []
    public var saved: Ordered<RoleSetting> = Ordered<RoleSetting>()
    public init() {}
    public init(_ json: JSON) {
        roles = json.at("roles")
        saved = json.at("saved")
    }
}
public struct AgentCard: Record {
    public var scope: String = ""
    public var who: String = ""
    public var role: String = ""
    public var state: String = ""
    public var source: String = ""
    public var time: String = ""
    public var activity: String = ""
    public var steps: [String] = []
    public var reportedModel: String = ""
    public var configuredModel: String = ""
    public var task: String?
    public init() {}
    public init(_ json: JSON) {
        scope = json.at("scope")
        who = json.at("who")
        role = json.at("role")
        state = json.at("state")
        source = json.at("source")
        time = json.at("time")
        activity = json.at("activity")
        steps = json.at("steps")
        reportedModel = json.at("reported_model")
        configuredModel = json.at("configured_model")
        task = json.at("task")
    }
}
