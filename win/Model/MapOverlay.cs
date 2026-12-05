using System.Text.Json;
using System.Text.Json.Serialization;

namespace ArchMap.Model;

public sealed record StepJudgment(string Key, string Result, string Reason);

public sealed class ProposalItem
{
    public string Key { get; set; } = "";
    public string Op { get; set; } = "";
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] public string? Id { get; set; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] public List<string>? Code { get; set; }
    [JsonExtensionData] public Dictionary<string, JsonElement> Fields { get; set; } = [];
}

public sealed class RosterEntry
{
    public string RoleId { get; set; } = "";
    public string RoleLabel { get; set; } = "";
    public string Duty { get; set; } = "";
    public string Agent { get; set; } = "";
    public string AgentName { get; set; } = "";
    public string Model { get; set; } = "";
    public string Effort { get; set; } = "";
    public string ModelText { get; set; } = "";
    public List<string> PlannedSteps { get; set; } = [];
    public string StageKind { get; set; } = "";
}

public sealed class DispatchScope
{
    public List<string> Steps { get; set; } = [];
    public List<string> AllowedSteps { get; set; } = [];
    public List<string> Files { get; set; } = [];
    public List<string> Approvals { get; set; } = [];
    public List<ProposalItem> Approved { get; set; } = [];
    public string? BusinessVersion { get; set; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] public Dictionary<string, string>? RoleAgents { get; set; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] public List<RosterEntry>? Roster { get; set; }
}

public sealed record ActivityEvent(string Id, string At, string Workspace, string Map,
    string Kind, string Agent, bool SelfReport, JsonElement Data);

public sealed class StepActivity
{
    public string? Status { get; set; }
    public Dictionary<string, string> Claims { get; set; } = [];
    public string? Progress { get; set; }
    public string? ProgressAgent { get; set; }
    public string? ProgressAt { get; set; }
    public StepJudgment? Verdict { get; set; }
    public Dictionary<string, StepJudgment> Judgments { get; set; } = [];
}

public sealed class AgentActivity
{
    public string RoleId { get; set; } = "";
    public string RoleLabel { get; set; } = "";
    public string Duty { get; set; } = "";
    public string Agent { get; set; } = "";
    public string AgentName { get; set; } = "";
    public string Model { get; set; } = "";
    public string Effort { get; set; } = "";
    public string ModelText { get; set; } = "";
    public string Status { get; set; } = "waiting";
    public string StatusDetail { get; set; } = "";
    public List<string> CurrentSteps { get; set; } = [];
    public List<string> PlannedSteps { get; set; } = [];
    public string LastProgress { get; set; } = "";
    public string ProgressSource { get; set; } = "";
    public string ProgressAt { get; set; } = "";
    public string UpdatedAt { get; set; } = "";
}

public sealed record TaskActivity(string Id, string Repo, string Map, string Base, string Phase,
    string Status, List<string> Claims, List<string> Changed, DispatchScope? Plan, ActivitySnapshot? Overlay,
    List<AgentActivity>? Agents = null);

public sealed class ActivitySnapshot
{
    public Dictionary<string, StepActivity> Steps { get; set; } = [];
    public Dictionary<string, string> Tests { get; set; } = [];
    public Dictionary<string, List<ActivityEvent>> ModuleEvidence { get; set; } = [];
    public List<ActivityEvent> Questions { get; set; } = [];
    public List<ActivityEvent> Proposals { get; set; } = [];
    public List<JsonElement> Stages { get; set; } = [];
    public List<StepJudgment> Judgments { get; set; } = [];
    public List<AgentActivity> WorkspaceAgents { get; set; } = [];
    public List<TaskActivity> Tasks { get; set; } = [];
}

public sealed record MapDifference(List<AnchorDiagnostic> Anchors, List<string> Touched,
    List<string> Files, List<string> NewFunctions, List<string> OutOfScope);

public sealed class MapOverlay
{
    public ActivitySnapshot Current { get; private set; } = new();
    public event EventHandler? Changed;
    internal void Update(ActivitySnapshot snapshot)
    {
        Current = snapshot;
        Changed?.Invoke(this, EventArgs.Empty);
    }
}
