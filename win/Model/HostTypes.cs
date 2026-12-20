using System.Text.Json;

namespace ArchMap.Model;

// The state archmap-host sends, one record per scope. Text is already filtered and worded there.

public sealed record Labelled(string Tone, string Text);

public sealed record ProjectState(string Name, string Map, string Repo, string Label, string Revision, string? ActivityRoot,
    Dictionary<string, List<string>>? Owners, Dictionary<string, string> Roles, ProjectMapState? MapState = null)
{
    public string RoleName(string id) => Roles.GetValueOrDefault(id, id);
}

/// <summary>
/// Optional parts on top of the core, for the whole program. The strict workflow (requirements and plans, dispatch, task
/// worktrees, item-by-item acceptance, merge) is one; the map, going below it, the to-do list copied to any agent and the
/// changes page are the core and always there.
/// </summary>
public sealed record ExtensionsState(bool Strict, bool Team);

/// <summary>Repositories looked at together: each with its colour and short name, the map to open, and where it stands.</summary>
public sealed record RepoGroupState(string Name, List<RepoItem>? Repos, string? Problem, bool CheckHourly = false);
public sealed record RepoItem(string Name, string Short, string Color, string? Url, bool Here, string? Repo, string? Map, bool Current,
    bool Dirty, int Behind, int Ahead, bool Alone, string? Busy, string? Problem, RepoPulled? Pulled, bool MapOnly = false);
public sealed record RepoPulled(string From, string To);
/// <summary>The assembly order being written for a new project, or the last one.</summary>
public sealed record AssemblyState(string State, string? Text, string? Problem, List<string>? Files = null, List<SourceChanged>? SourcesChanged = null);
/// <summary>What a step would take along if added to a new project: its files and lines, each function, the steps it
/// needs; "reading" while the code is read.</summary>
public sealed record TakePreviewState(string Key, string State, int Files, long Lines, List<TakeFunction>? Functions,
    List<string>? Needs, int Outside, string? Problem);
public sealed record TakeFunction(string File, string Name, int Line, int EndLine);
/// <summary>A source repository changed while a new project was being put together: which, and its files.</summary>
public sealed record SourceChanged(string Name, List<string> Files);
/// <summary>The system map being made, or the last one made: where it is, and how many connections it found.</summary>
public sealed record SystemMapState(string State, string? Map, int Repos, int Links, int Maybe, int Lost, string? Problem, List<string>? MapOnly = null);

/// <summary>
/// What is not yet committed in the open checkout, whoever changed it: by step, the functions touched; files no step owns;
/// and against the last order copied, what is outside its scope. Files are relative to the repository.
/// </summary>
public sealed record WorkspaceState(Dictionary<string, List<WorkspaceTouch>>? Steps, List<WorkspaceFile>? Outside, int Files,
    WorkspaceScope? Scope, int? OutOfScope, string? Problem, WorkspacePulled? Pulled = null);
/// <summary>What the last pull brought into the open checkout, on the steps it touched, until the person has seen it.</summary>
public sealed record WorkspacePulled(string From, string To, int Files, Dictionary<string, List<WorkspaceTouch>>? Steps, int Outside);
/// <summary>A function a change falls in; no name means a change outside any function in a file the step names whole.</summary>
public sealed record WorkspaceTouch(string Name, string File, int Line, int EndLine, bool? InScope);
public sealed record WorkspaceFile(string File, bool? InScope);
public sealed record WorkspaceScope(string Label, int Files, long At);

public sealed record RecentMap(string Map, string? Repo, string Label);
/// <remarks><c>FromCode</c>: the map has no steps and can be drafted from its code, with no model.</remarks>
public sealed record ProjectMapState(int Steps, bool Empty, int Problems, string? Pending, DraftInfo? Draft = null, bool FromCode = false,
    Dictionary<string, List<string>>? Overview = null);
/// <summary>A first map made from the code: the stages nobody has looked at yet, and how much code it reaches.</summary>
public sealed record DraftInfo(List<string>? Unreviewed, DraftCoverage? Coverage);
/// <remarks><c>Unreadable</c>: files the code reader stopped on, left out of the map (relative to the repository).</remarks>
public sealed record DraftCoverage(int Files, int Covered, int Anchored, List<DraftLeft>? Left, List<DraftAside>? Aside,
    [property: System.Text.Json.Serialization.JsonPropertyName("left_dirs")] int LeftDirs = 0, List<string>? Unreadable = null,
    int? Indexed = null, [property: System.Text.Json.Serialization.JsonPropertyName("via_calls")] int ViaCalls = 0,
    [property: System.Text.Json.Serialization.JsonPropertyName("without_functions")] List<string>? WithoutFunctions = null,
    List<string>? Unreached = null);
public sealed record DraftLeft(string Dir, int Files);
public sealed record DraftAside(string Why, int Files);
/// <summary>A first map being made: <c>State</c> is reading, stopping, done, empty, failed or cancelled; <c>Stage</c> the part
/// of the reading under way (listing, reading, unreadable, relating, drafting, checking); <c>Retry</c> whether reading
/// again may go better.</summary>
public sealed record CreatingState(long Asked, string State, string? Problem, double? Seconds, CreatingSummary? Summary, string? Stage = null, bool Retry = false, bool Opened = false,
    string? Name = null, long Started = 0, bool Aside = false, string? Map = null, string? Repo = null, string? Source = null);
public sealed record CreatingSummary(int Stages, int Steps, int Files, int Covered, bool Overview = false);
/// <summary>A map update an agent handed in: the items left to decide, or why the whole update was refused.</summary>
public sealed record MapUpdateState(List<MapUpdateItem>? Items, string? Problem);
public sealed record MapUpdateItem(string Key, string Kind, string Title, List<string>? Before, List<string>? After, string? Refused);

public sealed record RepoState(string Tone, string Text, string Hint, long? CheckedAt, bool Checking);

public sealed record TodoWork(bool WritesMap, string Files);
public sealed record MapTodo(string Kind, string Title, List<string> Steps);
public sealed record TodoItem(string Key, string Step, string? Title, bool Checked, string Note, List<string> Roles,
    List<string> Targets, TodoWork? Work, Basket? Basket, bool Editable, MapTodo? Map = null);
public sealed record RoleSplit(string Role, List<string> Steps);
public sealed record TodoState(List<TodoItem> Items, int Selected, List<RoleSplit> Split, List<string> Unowned, bool Preparing);

public sealed class RoleSetting
{
    public string Provider { get; set; } = "";
    public string Model { get; set; } = "";
    public string Effort { get; set; } = "";
    public string Reviewer { get; set; } = "";
    [System.Text.Json.Serialization.JsonPropertyName("review_agent")] public string ReviewAgent { get; set; } = "manual";
    [System.Text.Json.Serialization.JsonPropertyName("review_model")] public string ReviewModel { get; set; } = "";
    [System.Text.Json.Serialization.JsonPropertyName("review_effort")] public string ReviewEffort { get; set; } = "";
}
public sealed record ReviewerChoice(string Provider, string Model, string Effort);
public sealed record ReviewEntry(string Step, string Note);
public sealed record RunLimits(uint? Actions = null, uint? Minutes = null);
/// <param name="Text">Every count, for a tooltip. <paramref name="Short"/> is the one line a page shows, when the host gives it.</param>
public sealed record UsageView(ulong Actions, ulong Seconds, string Text, ulong? Calls = null,
    ulong? InputTokens = null, ulong? OutputTokens = null, ulong? CachedTokens = null, string? Short = null)
{
    public string Line => Short is { Length: > 0 } s ? s : Text;
}
public sealed record ReviewRole(string Id, string Name, List<string> Steps, List<string> Files, List<string>? Candidates,
    List<string> DependsOn, List<string> Tests, RoleSetting Setting, string Prompt, ReviewerChoice Reviewer, List<Labelled>? Limits,
    List<AcceptanceItemView>? Acceptance = null);
/// <summary>One line of the local check. Detail is how it was found out, for whoever wants to know.</summary>
public sealed record CheckLine(string Text, string? Detail);
public sealed record ReviewState(string Branch, string Base, string MapRevision, string Revision, List<ReviewEntry> Entries,
    List<ReviewRole> Roles, bool Ready, bool Busy, bool Passed, List<string> Problems, List<CheckLine>? Results,
    RunLimits? Limits = null, Dictionary<string, List<string>>? Models = null, bool Trial = false, List<string>? TrialGroups = null);

public sealed record RunningTask(string Id, string Label, string? Stage, long StartedAt, string? Current, bool Stopping, bool Stoppable);
public sealed record RunningState(List<RunningTask> Tasks, List<string> Steps);

public sealed record RequirementRef(string Goal, int Version);
public sealed record TaskRequirement(string Goal, int Version, List<string> Items);
public sealed record RequirementStatus(string State, string Text, string Tone, int Total, int Version, int? Passed = null);
public sealed record RequirementStep(string Requirement, string State, string Text, string Tone, string Goal, int More = 0);
public sealed record RequirementTask(string Task, int Version, string State, string Tone, string? Title = null, string? Next = null);
public sealed record RequirementView(string Id, string Goal, int Version, List<string> Acceptance, List<string> Steps,
    List<RequirementTask> Tasks, RequirementStatus? Status = null);
public sealed record RequirementsState(List<RequirementView> Items, Dictionary<string, RequirementStep>? Steps = null);

public sealed record DecisionTarget(string Page, string? Task = null, string? Stage = null, string? Question = null, string? Proposal = null);
public sealed record DecisionItem(string Key, string Kind, string Title, string Why, List<string> Steps, string Tone, string Since, DecisionTarget Target);
public sealed record DecisionsState(List<DecisionItem> Items);

public sealed record TaskCard(string Id, string Group, long? Attempt, string? Phase, string? Tone, string? Title = null,
    List<RequirementRef>? Requirements = null, bool CanUndo = false);
public sealed record StepTask(string Task, string State, string Tone);
public sealed record TasksState(string? Error, List<TaskCard>? Cards, Dictionary<string, List<StepTask>>? Steps, List<string>? Warnings);

public sealed record Guidance(string Tone, string Title, string Hint);
public sealed record DeliveryView(string Note, List<string> Files, string Snapshot, bool HasDiff);
public sealed record StageReviewView(bool Passed, string Reviewer, long Attempt, string Evidence, string Snapshot);
public sealed record ItemStageVerdict(string Stage, string Role, string Verdict, string Reason);
public sealed record AcceptanceRow(string Key, string Text, string Status, List<ItemStageVerdict> Stages);
public sealed record AcceptanceView(bool Applies, List<AcceptanceRow> Rows);
public sealed record StepsCompare(bool Pending, List<string> Planned, List<string> Touched, List<string> Extra);
public sealed record AcceptanceItemView(string Key, string Text, string? Verdict, string? Reason);
public sealed record StageView(string Id, string Role, string Provider, string Model, string Effort, string Reviewer,
    string? ReviewProvider, string State, string Tone, List<string> Steps, List<string> Files, List<string> DependsOn,
    List<string> RequiredTests, Guidance Guidance, string? StartBlocked, string? Expected, DeliveryView? Delivery, StageReviewView? Review,
    List<AcceptanceItemView>? Acceptance = null, UsageView? Usage = null, RunLimits? Limits = null, string? ReviewModel = null,
    string? ReviewEffort = null, int? ProjectTestCount = null);
public sealed record OutcomeView(string Text, string Tone, string Kind, string? Commit, string? Reason);
public sealed record RedlineRow(string Title, string Result, string Tone, string Detail,
    string? Test = null, List<string>? Outside = null);
public sealed record RedlineView(string State, string? Error, List<RedlineRow>? Rows, int Passed, int Total, string? Scope);
public sealed record LogRow(long Seq, string Icon, string Title, string? Detail, bool Code, List<string> Files, int MoreFiles,
    Labelled? Outcome, bool Live, string Time, string FullTime, LogSource Source, string Facts, string Kind, string Payload, bool PayloadCut, string? At = null);
public sealed record LogSource(string Text, string Tone, string Hint);
/// <param name="Page">Which page this is, counted from the newest; <paramref name="Pages"/> is how many there are.</param>
public sealed record LogView(List<LogRow> Rows, bool Newer, bool Older, int Page = 0, int Pages = 0);
public sealed record TestView(string Name, string Status, string Detail, int? ExitCode, string? Report, bool HasCommand,
    bool CommandHidden, string? Command, string Tone = "neutral", bool BuiltIn = false);
public sealed record ExternalMap(string Target, string Diff, bool Truncated);
public sealed record MergeView(string Target, long Attempt, string Base, string Snapshot, List<string> Files, ExternalMap? External);
public sealed record RevertCommit(string Subject, string When);
public sealed record RevertConflict(string File, List<RevertCommit> Commits);
public sealed record RevertView(bool Ready, string Target, List<string> Files, bool External,
    List<RevertConflict> Conflicts, string Message, string Why, string? Form = null);
public sealed record ChangesView(List<string> Files, string Diff, bool Truncated);
public sealed record TaskState(string Id, string Path, string Base, long Attempt, string? Phase, string? Tone, RunningTask? Running,
    string? Stamp, ChangesView? Changes, bool Legacy, string? PlanBase, string? Next, string? Suggested, List<StageView>? Stages,
    string? ReviewBlocked, string? AcceptBlocked, bool Receipt, bool Merged, OutcomeView? Outcome, RedlineView? Redlines,
    LogView? Log, Dictionary<string, List<TestView>>? Tests, MergeView? Merge, string? Title = null,
    List<TaskRequirement>? Requirements = null, AcceptanceView? Acceptance = null, StepsCompare? Compare = null,
    UsageView? Usage = null, RevertView? Revert = null, bool CanPrepareRevert = false, string? TrialGoal = null);

public sealed record TaskInfoState(string Title, string Text, bool Busy);

public sealed record DiffLine(bool Added, string Text);
public sealed record PlanWork(string Title, string Detail, string Role, List<string> Targets, bool WritesMap, List<string> Files);
public sealed record PlanView(string Goal, List<string> Journey, List<string> Acceptance, List<string> Alternatives, List<PlanWork> Work);
public sealed record ChatTurn(int Index, string Mode, string ModeName, string User, string Response, string Provider,
    string Requested, string Actual, string Effort, bool Failed, bool Proposal, bool Current, int Version, List<string> Steps,
    List<string> Files, List<string> Evidence, List<DiffLine>? Diff, PlanView? Plan, string? Requirement = null,
    UsageView? Usage = null);
public sealed record LiveTurn(string User, string Mode, string Provider, string Requested, string Actual, string Response,
    string Now, long StartedAt, bool Stopping);
public sealed record ContextItem(string Kind, string Label, int Bytes, bool Secret);
public sealed record ContextPreview(List<ContextItem> Items, int Total, int Limit, string Access, string? Problem);
public sealed record ChatState(string Mode, bool History, string Provider, string ProviderName, string Model, string Effort,
    List<string> Models, List<string> Efforts, string Catalog, bool CatalogBusy, string Draft, List<string> Steps,
    List<string> Files, int? FeedbackTo, int Page, int Pages, List<ChatTurn> Turns, LiveTurn? Live, ContextPreview? Context = null);

public sealed record NamedStep(string Id, string Title);
public sealed record ActivityDiagnostic(string Text, string? Raw);
public sealed record ActivityState(bool Task, string Map, string Note, bool Busy, string? ReadOnly, JsonElement Questions,
    JsonElement Proposals, List<string>? Functions, List<ActivityDiagnostic>? Diagnostics, List<NamedStep>? Steps);

public sealed record ProjectRole(string Id, string Name, string? Duty, RoleSetting Value, RoleSetting Default);
public sealed record RolesView(List<ProjectRole> Roles, Dictionary<string, RoleSetting> Saved);
public sealed record AgentCard(string Scope, string Who, string Role, string State, string Source, string Time, string Activity,
    List<string> Steps, string ReportedModel, string ConfiguredModel, string? Task = null);

/// <summary>
/// What people call a task: the titles of the steps it works on. Its id tells programs apart and is not shown, so every
/// page that mentions a task asks here.
/// </summary>
public static class TaskNames
{
    static Dictionary<string, string> titles = [];

    public static void Update(TasksState? state) =>
        titles = state?.Cards?.Where(c => c.Title is { Length: > 0 }).ToDictionary(c => c.Id, c => c.Title!) ?? [];

    /// <summary>A task without steps the map knows keeps its id: that is all there is to tell it by.</summary>
    public static string Of(string? id) => id == null ? "" : titles.GetValueOrDefault(id, id);
}
