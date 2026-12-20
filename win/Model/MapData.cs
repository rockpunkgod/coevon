using ArchMap.Ui;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace ArchMap.Model;

// ------------------------------------------------------------------ the export JSON (archmap.py export)

public sealed class MapDoc
{
    public string Revision { get; set; } = "";
    public List<string> ExcludedFunctions { get; set; } = [];
    public ActivitySnapshot Activity { get; set; } = new();
    public DispatchScope? Plan { get; set; }
    public string? Project { get; set; }
    public string? Summary { get; set; }
    public string? Root { get; set; }
    public string? Version { get; set; }
    public string? Rules { get; set; }
    public string? Repo { get; set; }
    public string? Tool { get; set; }
    public string? Map { get; set; }
    public string? Start { get; set; }
    public string? SpineNote { get; set; }
    public List<Lane> Lanes { get; set; } = new();
    public List<Stage> Stages { get; set; } = new();
    public List<Module> Modules { get; set; } = new();
    public List<FlowRef> Loops { get; set; } = new();
    public List<FlowRef> Links { get; set; } = new();
    public List<ExitRef> Exits { get; set; } = new();
    public List<HistoryEntry> History { get; set; } = new();
    public Resolved Resolved { get; set; } = new();
    /// <summary>On a new project put together from modules: the repositories they come from.</summary>
    public List<SourceRef>? Sources { get; set; }
}

public sealed class SourceRef
{
    public string Name { get; set; } = "";
    public string? Url { get; set; }
}

/// <summary>Where a step of a new project comes from: the repository, its step there, and the commit then.</summary>
public sealed class StepFrom
{
    public string Source { get; set; } = "";
    public string Step { get; set; } = "";
    public string Commit { get; set; } = "";
}

/// <summary>How a step taken from another repository is used, and what to add and take out.</summary>
public sealed class StepPlan
{
    public string How { get; set; } = "as_is";
    public string Add { get; set; } = "";
    public string Remove { get; set; } = "";
    /// <summary>Functions it would take along that are left out, as <c>file:name</c>.</summary>
    public List<string>? Drop { get; set; }
}

public sealed class Lane
{
    public string Id { get; set; } = "";
    public string Label { get; set; } = "";
    public string? Note { get; set; }
}

public sealed class Stage
{
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    public string? Lane { get; set; }
    public bool Main { get; set; }
    public bool Parallel { get; set; }
    public string? Handoff { get; set; }
    public string? HandoffNote { get; set; }
    public string? Tag { get; set; }
    public string? Where { get; set; }
    public string? States { get; set; }
    public string? Exit { get; set; }
    public List<Step> Nodes { get; set; } = new();
}

public sealed class Step
{
    public Dictionary<string, string> Criteria { get; set; } = [];
    public List<string> Tests { get; set; } = [];
    public string Id { get; set; } = "";
    public string Title { get; set; } = "";
    public string? What { get; set; }
    public string? State { get; set; }
    public string? Timing { get; set; }
    public string? Records { get; set; }
    public string? Group { get; set; }
    public List<string> Code { get; set; } = new();
    public List<CodeAnchor>? Anchors { get; set; }
    public StepFrom? From { get; set; }
    public StepPlan? Plan { get; set; }
    public List<string> Settings { get; set; } = new();
    public List<string> Modules { get; set; } = new();
}

public sealed class Module
{
    public string Id { get; set; } = "";
    public string Name { get; set; } = "";
    public string? Kind { get; set; }
    public string? Group { get; set; }
    public string? What { get; set; }
    public string? Source { get; set; }
    public List<string> Code { get; set; } = new();
    public List<CodeAnchor>? Anchors { get; set; }
    public List<string> Match { get; set; } = new();
    public List<string> Via { get; set; } = new();
    public List<Dictionary<string, JsonElement>> Pins { get; set; } = new();
    public List<Dictionary<string, JsonElement>> Irq { get; set; } = new();
    public List<Dictionary<string, JsonElement>> Dma { get; set; } = new();
    public Dictionary<string, JsonElement> Config { get; set; } = new();
}

public sealed class FlowRef
{
    public string From { get; set; } = "";
    public string To { get; set; } = "";
    public string? Label { get; set; }
    public string? Evidence { get; set; }
    public string? Certainty { get; set; }
    public JsonElement? Source { get; set; }
    public JsonElement? Ref { get; set; }
    public JsonElement? EvidenceDetails { get; set; }
}

public sealed class ExitRef
{
    public string From { get; set; } = "";
    public string? Label { get; set; }
    public string? Note { get; set; }
}

public sealed class HistoryEntry
{
    public string? Kind { get; set; }
    public string? Agent { get; set; }
    public string? Question { get; set; }
    public string? Answer { get; set; }
    public List<string> Options { get; set; } = [];
    public string? At { get; set; }
    public List<string> Ids { get; set; } = new();
    public string? Note { get; set; }
    public string? Rev { get; set; }
    public string? By { get; set; }
}

public sealed class CodeAnchor
{
    public string Id { get; set; } = "";
    public string Kind { get; set; } = "";
    public string File { get; set; } = "";
    public string? Symbol { get; set; }
    public string? Language { get; set; }
    public string? SignatureHash { get; set; }
    public string? BodyHash { get; set; }
    public string? HashVersion { get; set; }
    public string? LastVerifiedCommit { get; set; }
}

public sealed class AnchorDiagnostic
{
    public string OwnerId { get; set; } = "";
    public string? AnchorId { get; set; }
    public string Status { get; set; } = "";
    public string Reason { get; set; } = "";
    public List<string> Flags { get; set; } = new();
    public JsonElement? Candidate { get; set; }
    public JsonElement? Snapshot { get; set; }
}

public sealed class Resolved
{
    public List<AnchorDiagnostic> Anchors { get; set; } = new();
    public Dictionary<string, Dictionary<string, LinkInfo>> Links { get; set; } = new();
    public List<Edge> Edges { get; set; } = new();
    public List<string> Problems { get; set; } = new();
    public Dictionary<string, TracePair> Traces { get; set; } = new();
    public TeamInfo Team { get; set; } = new();
}

public static class AgentKinds
{
    public const string Codex = "codex";
    public const string Claude = "claude";
    public const string Gemini = "gemini";

    public static readonly string[] All = [Codex, Gemini, Claude];

    public static string Normalize(string? agent) => (agent ?? "").Trim().ToLowerInvariant() switch
    {
        "claude" or "claude code" or "claude-code" => Claude,
        "gemini" or "agy" or "antigravity" => Gemini,
        "codex" => Codex,
        var other => other,
    };

    public static bool IsKnown(string? agent) => Normalize(agent) is Codex or Claude or Gemini;

    public static string DisplayName(string? agent, string? fallback = null) => Normalize(agent) switch
    {
        Claude => "Claude Code",
        Gemini => "Gemini",
        Codex => "Codex",
        _ => !string.IsNullOrWhiteSpace(fallback) ? fallback! : (agent ?? ""),
    };

    public static string DefaultModel(string? agent) => Normalize(agent) switch
    {
        Claude => "claude-opus-5-5",
        Gemini => "gemini-4-neon",
        _ => "gpt-6.2-astra",
    };

    public static string DefaultDisplayModel(string? agent) => Normalize(agent) switch
    {
        Claude => "Opus 5.5",
        Gemini => "Gemini 4 Neon",
        _ => "GPT-6.2 Astra",
    };

    public const string DefaultEffort = "xhigh";

    public static string ServiceNotice(string? agent, string? modelText = null)
    {
        var suffix = string.IsNullOrWhiteSpace(modelText) ? Tr.T("group-drawn-end") : Tr.T("mapdata-model", ("modelText", modelText));
        return Normalize(agent) switch
        {
            Claude => Tr.T("mapdata-claude-code-sends-list") + suffix,
            Gemini => Tr.T("mapdata-gemini-agy-sends-list") + suffix,
            Codex => Tr.T("mapdata-codex-sends-list-project") + suffix,
            _ => Tr.T("mapdata-runs-list", ("displayName", DisplayName(agent))) + suffix,
        };
    }

    public static string ProposalServiceNotice(string? agent) => Normalize(agent) switch
    {
        Claude => Tr.T("mapdata-claude-code-sends-plan"),
        Gemini => Tr.T("mapdata-gemini-agy-sends-plan"),
        Codex => Tr.T("mapdata-codex-sends-plan-project"),
        _ => Tr.T("mapdata-carries-out-plan", ("displayName", DisplayName(agent))),
    };
}

/// <summary>Who changes which code (archmap.py team_of + owners): the standing split, or the map's own "team".</summary>
public sealed class TeamInfo
{
    public string Source { get; set; } = "";
    public string? Note { get; set; }
    public string User { get; set; } = "";
    public List<Role> Roles { get; set; } = new();
    public Dictionary<string, List<string>> Owners { get; set; } = new();
}

public sealed class Role
{
    public string? SourceLabel { get; set; }
    public string Id { get; set; } = "";
    public string Label { get; set; } = "";
    public string Agent { get; set; } = "";
    public string AgentName { get; set; } = "";
    public string Duty { get; set; } = "";
    public string? Brief { get; set; }
    public string? Accepts { get; set; }
    public List<string> Owns { get; set; } = new();
    public List<string> Except { get; set; } = new();
    public string Title => Tr.T("mapdata-text", ("label", Label), ("agentName", (string.IsNullOrWhiteSpace(AgentName) ? AgentKinds.DisplayName(Agent) : AgentName)));

    public Role CloneWithAgent(string? agent = null)
    {
        var resolved = string.IsNullOrWhiteSpace(agent) ? AgentKinds.Normalize(Agent) : AgentKinds.Normalize(agent);
        return new Role
        {
            Id = Id,
            Label = Label,
            SourceLabel = SourceLabel,
            Agent = resolved,
            AgentName = AgentKinds.DisplayName(resolved, AgentName),
            Duty = Duty,
            Brief = Brief,
            Accepts = Accepts,
            Owns = new List<string>(Owns),
            Except = new List<string>(Except),
        };
    }
}

public sealed class LinkInfo
{
    public string How { get; set; } = "用";
    public bool Auto { get; set; }
    public string? At { get; set; }
}

public sealed class Edge
{
    public string Source { get; set; } = "";
    public string Target { get; set; } = "";
    public string Kind { get; set; } = "";
    public string? Label { get; set; }
    public bool Auto { get; set; }
    public bool TraceOnly { get; set; }
    public bool Legacy { get; set; }
    public string? Evidence { get; set; }
    public string? Certainty { get; set; }
    public JsonElement? EvidenceSource { get; set; }
    public JsonElement? Ref { get; set; }
    public JsonElement? EvidenceDetails { get; set; }
}

public sealed class TracePair
{
    public Dictionary<string, int> Down { get; set; } = new();
    public Dictionary<string, int> Up { get; set; } = new();
}

// ------------------------------------------------------------------ what the views use

/// <summary>A way to change the selection. <see cref="Label"/> and <see cref="Line"/> are the change order's own words (an
/// order is written for an agent and stays in Chinese); <see cref="Shown"/> is what the person sees.</summary>
public sealed record ActionKind(string Key, string Label, string Line)
{
    public string Shown => Tr.T("action-" + Key);
}

public sealed class Basket
{
    public ProposalItem? Difference { get; set; }
    public string? Approval { get; set; }
    public List<string> Ids { get; set; } = new();
    public string Action { get; set; } = "optimize";
    public List<string> Goals { get; set; } = new();
    public string Note { get; set; } = "";
}

public sealed class MapData
{
    public Guide? Features { get; internal set; }
    internal SignalOverlay? Signals { get; set; }
    public MapOverlay Overlay { get; }
    public IReadOnlyList<Role> DefaultRoles { get; }
    public static readonly ActionKind[] Actions =
    {
        new("optimize", "优化这一段", "优化选中的部分（保持它对外的作用，改进做法）"),
        new("change", "改做法", "修改选中部分的做法"),
        new("before", "在前面加一步", "在选中部分之前插入一个新步骤"),
        new("after", "在后面加一步", "在选中部分之后插入一个新步骤"),
        new("config", "改接口配置", "修改选中接口模块的配置或用法（引脚、速率、中断、DMA、权限、参数……）"),
        new("remove", "去掉", "去掉选中的部分（先说明会影响哪些步骤，再动手）"),
        new("ask", "先问清楚", "先解释选中部分现在怎么做、为什么这样做，不改代码"),
    };
    public static readonly string[] Goals = { "更准", "更快", "更省钱", "更稳", "更省资源", "更好维护" };
    static readonly string[] GoalKeys = { "accurate", "faster", "cheaper", "steadier", "lighter", "maintainable" };

    /// <summary>A goal as the person sees it; it is kept, and written into the change order, as the Chinese word.</summary>
    public static string GoalShown(string goal) => Array.IndexOf(Goals, goal) is var i and >= 0 ? Tr.T("goal-" + GoalKeys[i]) : goal;

    /// <summary>How a step relates to a module, strongest first.</summary>
    public static readonly string[] HowOrder = { "收", "读", "写", "配置", "用", "中断" };
    public static readonly HashSet<string> Inbound = new() { "收", "读", "中断" };
    static readonly string[] HowKeys = { "receive", "read", "write", "configure", "use", "interrupt" };

    /// <summary>A step's relation to a module as the person reads it. The map writes it in its own words (收, 读, 写, 配置,
    /// 用, 中断); anything else is shown as written.</summary>
    public static string FlowLink(string module, string how)
    {
        var index = Array.IndexOf(HowOrder, how);
        var verb = index >= 0 ? Tr.T("flow-verb-" + HowKeys[index]) : Tr.Data(how);
        return Tr.T("flow-module-link", ("module", module), ("how", verb));
    }

    public static string HowShown(string? how) => Array.IndexOf(HowOrder, how) is var i and >= 0 ? Tr.T("how-" + HowKeys[i]) : how ?? "";

    public MapDoc Doc { get; }
    public string MapPath { get; }
    public string Project { get; }
    public string Root { get; }
    public IReadOnlyList<Stage> Stages => Doc.Stages;
    public IReadOnlyList<Module> Modules => Doc.Modules;
    public IReadOnlyList<Lane> Lanes { get; }
    public List<Step> Nodes { get; } = new();
    public List<Step> MainNodes { get; } = new();
    public Dictionary<string, Step> ById { get; } = new();
    public Dictionary<string, Stage> StageById { get; } = new();
    public Dictionary<string, Stage> StageOf { get; } = new();
    public Dictionary<string, Module> ModById { get; } = new();
    /// <summary>module id → (step id, link) for every step that touches it.</summary>
    public Dictionary<string, List<(string Step, LinkInfo Info)>> Users { get; } = new();
    public Dictionary<string, int> Rank { get; } = new();
    public HashSet<string> Recent { get; } = new();
    public Dictionary<string, int> LaneSlot { get; } = new();

    public MapData(MapDoc doc, string mapPath) : this(doc, mapPath, null, null) { }

    MapData(MapDoc doc, string mapPath, MapOverlay? sharedOverlay, IReadOnlyList<Role>? defaultRoles)
    {
        Doc = doc;
        Overlay = sharedOverlay ?? new MapOverlay();
        if (sharedOverlay == null) Overlay.Update(doc.Activity);
        DefaultRoles = defaultRoles ?? doc.Resolved.Team.Roles.Select(r => r.CloneWithAgent()).ToList();
        MapPath = mapPath;
        Project = string.IsNullOrWhiteSpace(doc.Project) ? (Directory.GetParent(Path.GetDirectoryName(mapPath) ?? "")?.Name ?? "") : doc.Project!;
        Root = (doc.Root ?? ".").Replace('\\', '/').TrimEnd('/');
        Lanes = doc.Lanes.Count > 0 ? doc.Lanes : new List<Lane> { new() { Id = "", Label = Tr.T("nav-flow") } };
        for (int i = 0; i < Lanes.Count; i++) LaneSlot[Lanes[i].Id] = i;
        foreach (var s in doc.Stages)
        {
            StageById[s.Id] = s;
            foreach (var n in s.Nodes)
            {
                Nodes.Add(n);
                ById[n.Id] = n;
                StageOf[n.Id] = s;
                if (s.Main) MainNodes.Add(n);
            }
        }
        foreach (var m in doc.Modules)
        {
            ModById[m.Id] = m;
            Users[m.Id] = new();
        }
        foreach (var (nid, mods) in doc.Resolved.Links)
            foreach (var (mid, info) in mods)
                if (Users.TryGetValue(mid, out var list)) list.Add((nid, info));
        int k = 0;
        foreach (var n in Nodes) Rank[n.Id] = k++;
        foreach (var m in doc.Modules) Rank[m.Id] = k++;
        foreach (var h in doc.History.TakeLast(5))
            foreach (var i in h.Ids) Recent.Add(i);
    }

    public static MapData Parse(string json, string mapPath)
    {
        var doc = JsonSerializer.Deserialize<MapDoc>(json, JsonOptions) ?? throw new InvalidDataException(Tr.T("mapdata-map-empty"));
        return new MapData(doc, mapPath);
    }

    public static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.SnakeCaseLower,
        PropertyNameCaseInsensitive = true,
        NumberHandling = JsonNumberHandling.AllowReadingFromString,
        ReadCommentHandling = JsonCommentHandling.Skip,
        AllowTrailingCommas = true,
        UnmappedMemberHandling = JsonUnmappedMemberHandling.Skip,
        Converters = { new LooseStringConverter(), new LooseStringListConverter() },
    };

    // ---------------------------------------------------------------- lookup

    public bool IsStep(string id) => ById.ContainsKey(id);
    public bool IsMod(string id) => ModById.ContainsKey(id);
    public bool Has(string id) => IsStep(id) || IsMod(id);
    public IReadOnlyList<string> Problems => Doc.Resolved.Problems;

    public string Title(string id) =>
        ById.TryGetValue(id, out var n) ? n.Title :
        ModById.TryGetValue(id, out var m) ? m.Name :
        StageById.TryGetValue(id, out var s) ? s.Name : id;

    public Lane LaneOf(string? laneId) => Lanes.FirstOrDefault(l => l.Id == laneId) ?? Lanes[0];
    IReadOnlyDictionary<string, string> displayRoles = new Dictionary<string, string>();

    public bool SetDisplayRoles(ProjectState? project)
    {
        var roles = project != null && MainWindow.SamePath(project.Map, MapPath) ? project.Roles : null;
        if (displayRoles.Count == (roles?.Count ?? 0)
            && displayRoles.All(pair => roles?.GetValueOrDefault(pair.Key) == pair.Value)) return false;
        displayRoles = roles ?? new Dictionary<string, string>();
        return true;
    }

    public string DisplayRole(string id) => displayRoles.GetValueOrDefault(id) ?? RoleById(id)?.Label ?? id;

    // A lane named after a project role uses the same name as the role card.
    public string LaneName(Lane lane)
    {
        var role = Team.Roles.FirstOrDefault(r => (r.SourceLabel ?? r.Label) == lane.Label);
        return role != null ? DisplayRole(role.Id) : lane.Label;
    }

    public int Slot(string? laneId) => laneId != null && LaneSlot.TryGetValue(laneId, out var i) ? i : 0;

    public Dictionary<string, LinkInfo> LinksOf(string stepId) =>
        Doc.Resolved.Links.TryGetValue(stepId, out var d) ? d : new();

    /// <summary>The line a step moves along: the whole main path for main stages, its own stage otherwise; modules form one line.</summary>
    public List<string> LineOf(string id)
    {
        if (StageOf.TryGetValue(id, out var s))
            return (s.Main ? MainNodes : s.Nodes).Select(n => n.Id).ToList();
        return Doc.Modules.Select(m => m.Id).ToList();
    }

    public List<string> SortIds(IEnumerable<string> ids) =>
        ids.Where(Has).Distinct().OrderBy(i => Rank.TryGetValue(i, out var r) ? r : int.MaxValue).ToList();

    public string FullPath(string file)
    {
        if (string.IsNullOrEmpty(Root) || Root == "." || Path.IsPathRooted(file) || (file.Length > 2 && file[1] == ':'))
            return file;
        return $"{Root}/{file}";
    }

    /// <summary>Absolute path of a code file on disk (for opening it).</summary>
    public string DiskPath(string file)
    {
        var full = FullPath(file);
        if (Path.IsPathRooted(full)) return full;
        var repo = Doc.Repo ?? Path.GetDirectoryName(Path.GetDirectoryName(MapPath)) ?? "";
        return Path.GetFullPath(Path.Combine(repo, full));
    }

    public static (string File, string Name) SplitAnchor(string anchor)
    {
        var i = anchor.IndexOf(':', anchor.Length > 2 && anchor[1] == ':' ? 2 : 0);
        return i < 0 ? (anchor.Trim(), "") : (anchor[..i].Trim(), anchor[(i + 1)..].Trim());
    }

    public List<string> CodeOf(string id) =>
        ById.TryGetValue(id, out var n) ? n.Code : ModById.TryGetValue(id, out var m) ? m.Code : new();

    // ---------------------------------------------------------------- selection helpers

    public bool Contiguous(IReadOnlyList<string> ids)
    {
        if (ids.Count == 0 || !ids.All(IsStep)) return false;
        var line = LineOf(ids[0]);
        if (!ids.All(i => LineOf(i).SequenceEqual(line))) return false;
        var idx = ids.Select(i => line.IndexOf(i)).ToList();
        for (int k = 1; k < idx.Count; k++) if (idx[k] != idx[k - 1] + 1) return false;
        return true;
    }

    public string Label(IReadOnlyList<string> ids) =>
        ids.Count == 0 ? "" : ids.Count == 1 ? ids[0] : Contiguous(ids) ? $"{ids[0]}–{ids[^1]}" : string.Join(Tr.T("list-sep"), ids);

    public (Step? Prev, Step? Next) Around(IReadOnlyList<string> ids)
    {
        var steps = ids.Where(IsStep).ToList();
        if (steps.Count == 0) return (null, null);
        var first = LineOf(steps[0]);
        var last = LineOf(steps[^1]);
        int a = first.IndexOf(steps[0]), b = last.IndexOf(steps[^1]);
        return (a > 0 ? ById[first[a - 1]] : null, b + 1 < last.Count ? ById[last[b + 1]] : null);
    }

    public Dictionary<string, int> Trace(string id, string direction)
    {
        if (!Doc.Resolved.Traces.TryGetValue(id, out var t)) return new();
        return direction == "up" ? t.Up : t.Down;
    }

    /// <summary>Everything reachable from the selection (not counting the selection), with the fewest hops.</summary>
    public Dictionary<string, int> Reach(IReadOnlyCollection<string> ids, string direction)
    {
        var outp = new Dictionary<string, int>();
        foreach (var i in ids)
            foreach (var (t, d) in Trace(i, direction))
                if (!ids.Contains(t) && (!outp.TryGetValue(t, out var o) || o > d)) outp[t] = d;
        return outp;
    }

    public Dictionary<string, List<string>> CodeGroups(IEnumerable<string> ids)
    {
        var groups = new Dictionary<string, List<string>>();
        foreach (var i in ids)
            foreach (var anchor in CodeOf(i))
            {
                var (file, name) = SplitAnchor(anchor);
                if (!groups.TryGetValue(file, out var list)) groups[file] = list = new();
                if (name.Length > 0 && !list.Contains(name)) list.Add(name);
            }
        return groups;
    }

    // ---------------------------------------------------------------- search

    public HashSet<string> Search(string query)
    {
        var terms = query.ToLowerInvariant().Split(' ', StringSplitOptions.RemoveEmptyEntries);
        var found = new HashSet<string>();
        if (terms.Length == 0) return found;
        foreach (var n in Nodes)
        {
            var s = StageOf[n.Id];
            var hay = string.Join(' ', n.Id, n.Title, n.What, n.State, n.Timing, n.Records, n.Group, string.Join(' ', n.Settings),
                string.Join(' ', n.Code), s.Name, s.Id).ToLowerInvariant();
            if (terms.All(hay.Contains)) found.Add(n.Id);
        }
        foreach (var m in Doc.Modules)
        {
            var hay = string.Join(' ', m.Id, m.Name, m.Kind, m.Group, m.What, string.Join(' ', m.Code), string.Join(' ', m.Match),
                string.Join(' ', m.Config.Select(kv => kv.Key + "=" + Str(kv.Value))),
                string.Join(' ', m.Pins.Select(p => string.Join(' ', p.Values.Select(Str))))).ToLowerInvariant();
            if (terms.All(hay.Contains)) found.Add(m.Id);
        }
        return found;
    }

    // ---------------------------------------------------------------- change notes

    public static string Str(JsonElement e) => e.ValueKind switch
    {
        JsonValueKind.String => e.GetString() ?? "",
        JsonValueKind.Null or JsonValueKind.Undefined => "",
        _ => e.GetRawText(),
    };

    public static string Get(Dictionary<string, JsonElement> d, string key) => d.TryGetValue(key, out var v) ? Str(v) : "";

    public TeamInfo Team => Doc.Resolved.Team;
    public Role? RoleById(string? id) => Team.Roles.FirstOrDefault(r => r.Id == id);
    public Role? DefaultRoleById(string? id) => DefaultRoles.FirstOrDefault(r => r.Id == id);

    /// <summary>Updates this map's effective role-to-agent assignments in place, always deriving from DefaultRoles.</summary>
    public void ApplyRoleAgents(IReadOnlyDictionary<string, string>? overrides)
    {
        var updated = new List<Role>(DefaultRoles.Count);
        foreach (var role in DefaultRoles)
        {
            var agent = overrides != null && overrides.TryGetValue(role.Id, out var picked) && AgentKinds.IsKnown(picked)
                ? AgentKinds.Normalize(picked) : role.Agent;
            updated.Add(role.CloneWithAgent(agent));
        }
        Doc.Resolved.Team.Roles = updated;
    }

    /// <summary>Returns a MapData view with frozen role-to-agent overrides applied, without mutating this instance.</summary>
    public MapData WithRoleAgents(IReadOnlyDictionary<string, string>? overrides)
    {
        var roles = new List<Role>(DefaultRoles.Count);
        foreach (var role in DefaultRoles)
        {
            var agent = overrides != null && overrides.TryGetValue(role.Id, out var picked) && AgentKinds.IsKnown(picked)
                ? AgentKinds.Normalize(picked) : role.Agent;
            roles.Add(role.CloneWithAgent(agent));
        }
        var team = new TeamInfo
        {
            Source = Doc.Resolved.Team.Source,
            Note = Doc.Resolved.Team.Note,
            User = Doc.Resolved.Team.User,
            Roles = roles,
            Owners = Doc.Resolved.Team.Owners,
        };
        var resolved = new Resolved
        {
            Anchors = Doc.Resolved.Anchors,
            Links = Doc.Resolved.Links,
            Edges = Doc.Resolved.Edges,
            Problems = Doc.Resolved.Problems,
            Traces = Doc.Resolved.Traces,
            Team = team,
        };
        var cloned = new MapDoc
        {
            Revision = Doc.Revision,
            ExcludedFunctions = Doc.ExcludedFunctions,
            Activity = Doc.Activity,
            Plan = Doc.Plan,
            Project = Doc.Project,
            Summary = Doc.Summary,
            Root = Doc.Root,
            Version = Doc.Version,
            Rules = Doc.Rules,
            Repo = Doc.Repo,
            Tool = Doc.Tool,
            Map = Doc.Map,
            Start = Doc.Start,
            SpineNote = Doc.SpineNote,
            Lanes = Doc.Lanes,
            Stages = Doc.Stages,
            Modules = Doc.Modules,
            Loops = Doc.Loops,
            Links = Doc.Links,
            Exits = Doc.Exits,
            History = Doc.History,
            Resolved = resolved,
        };
        return new MapData(cloned, MapPath, Overlay, DefaultRoles);
    }

    /// <summary>The roles whose files a set of steps and modules touch, most files first.</summary>
    public List<Role> RolesOf(IEnumerable<string> ids)
    {
        var count = new Dictionary<string, int>();
        foreach (var i in ids)
            if (Team.Owners.TryGetValue(i, out var rs))
                for (int k = 0; k < rs.Count; k++) count[rs[k]] = count.GetValueOrDefault(rs[k]) + (k == 0 ? 2 : 1);
        var roles = count.OrderByDescending(kv => kv.Value).Select(kv => RoleById(kv.Key)).OfType<Role>().ToList();
        if (roles.Count == 0 && Team.Roles.Count > 0) roles.Add(Team.Roles[0]);
        return roles;
    }

    public string TeamLine(IEnumerable<string> ids)
    {
        if (Team.Roles.Count == 0) return "";
        var roles = RolesOf(ids);
        var head = roles.Count == 1 ? $"归{roles[0].Title}" : $"主要归{roles[0].Title}，{string.Join("、", roles.Skip(1).Select(r => r.Title))}负责其中属于他们的文件";
        var acceptor = Team.Roles.FirstOrDefault(r => r.Accepts != null && roles.Any(x => x.Id == r.Accepts));
        return $"【分工】{head}" + (acceptor != null ? $"；{acceptor.Title}验收" : "") + "。只改自己负责的文件，别人的部分写成改动单交过去。";
    }

    public string ToolPath => Doc.Tool ?? "archmap.py";
    public string Repo => Doc.Repo ?? Path.GetDirectoryName(Path.GetDirectoryName(MapPath)) ?? "";

    public string Brief(IEnumerable<string> idsIn, string action = "optimize", IEnumerable<string>? goals = null, string note = "", bool withHowto = true)
    {
        var ids = SortIds(idsIn);
        if (ids.Count == 0) return "";
        var line = Actions.FirstOrDefault(a => a.Key == action)?.Line ?? Actions[0].Line;
        var (prev, next) = Around(ids);
        var where = new List<string>();
        foreach (var i in ids)
        {
            var w = IsStep(i) ? $"{StageOf[i].Id} {StageOf[i].Name}" : $"接口 · {ModById[i].Group}";
            if (!where.Contains(w)) where.Add(w);
        }
        var o = new List<string> { $"【改动位置】{Label(ids)}（{Project} 架构地图 · {string.Join("、", where)}）" };
        foreach (var i in ids)
            o.Add(IsStep(i) ? $"  - {i} {ById[i].Title}" : $"  - {i} {ModById[i].Name}（接口模块，{ModById[i].Kind}）");
        o.Add($"【动作】{line}");
        var team = TeamLine(ids);
        if (team.Length > 0) o.Add(team);
        var g = goals?.ToList() ?? new();
        if (g.Count > 0) o.Add($"【目标】{string.Join("、", g)}");
        o.Add($"【要改的】{(string.IsNullOrWhiteSpace(note) ? "（见下面我的说明）" : note.Trim())}");
        o.Add("【现在怎么做】");
        foreach (var i in ids)
        {
            if (IsStep(i))
            {
                if (!string.IsNullOrEmpty(ById[i].What)) o.Add($"  - {i}：{ById[i].What}");
                continue;
            }
            var m = ModById[i];
            if (!string.IsNullOrEmpty(m.What)) o.Add($"  - {i}：{m.What}");
            var cfg = string.Join("；", m.Config.Take(12).Select(kv => $"{kv.Key}={Str(kv.Value)}"));
            if (cfg.Length > 0) o.Add($"  - {i} 配置：{cfg}");
            if (m.Pins.Count > 0) o.Add($"  - {i} 引脚：" + string.Join("、", m.Pins.Select(p => $"{Get(p, "pin")} {Get(p, "signal")}".Trim())));
            if (m.Irq.Count > 0) o.Add($"  - {i} 中断：" + string.Join("、", m.Irq.Select(q => $"{Get(q, "name")} 优先级 {Get(q, "priority")}")));
            if (m.Dma.Count > 0) o.Add($"  - {i} DMA：" + string.Join("；", m.Dma.Select(d => string.Join(' ', d.Values.Select(Str)))));
            if (Users.TryGetValue(i, out var us) && us.Count > 0)
                o.Add($"  - 用到 {i} 的步骤：" + string.Join("、", us.Select(u => $"{u.Step}（{u.Info.How}）")));
        }
        var mods = new Dictionary<string, SortedSet<string>>();
        foreach (var i in ids)
            foreach (var (mid, info) in LinksOf(i))
            {
                if (!mods.TryGetValue(mid, out var set)) mods[mid] = set = new(StringComparer.Ordinal);
                set.Add(info.How);
            }
        if (mods.Count > 0)
            o.Add("【涉及接口】" + string.Join("、", mods.Select(kv => $"{Title(kv.Key)}（{kv.Key}，{string.Join("/", kv.Value)}）")));
        o.Add("【代码】");
        foreach (var (file, names) in CodeGroups(ids))
            o.Add($"  - {FullPath(file)}" + (names.Count > 0 ? $"  {string.Join("、", names)}" : ""));
        if (prev != null || next != null)
            o.Add($"【前后】{(prev != null ? prev.Id + " " + prev.Title : "无")} → [选中部分] → {(next != null ? next.Id + " " + next.Title : "无")}");
        var items = ids.Select(i => (Id: i, Step: ById.GetValueOrDefault(i))).ToList();
        var states = items.Where(x => !string.IsNullOrEmpty(x.Step?.State)).Select(x => x.Step!.State!).Distinct().ToList();
        var timing = items.Where(x => !string.IsNullOrEmpty(x.Step?.Timing)).Select(x => $"{x.Id} {x.Step!.Timing}").ToList();
        var settings = items.Where(x => x.Step != null).SelectMany(x => x.Step!.Settings).Distinct().OrderBy(s => s, StringComparer.Ordinal).ToList();
        if (states.Count > 0) o.Add("【状态】" + string.Join("；", states));
        if (timing.Count > 0) o.Add("【时序】" + string.Join("；", timing));
        if (settings.Count > 0) o.Add("【相关设置】" + string.Join("、", settings));
        var down = Reach(ids, "down").Keys.OrderBy(i => Rank.GetValueOrDefault(i, int.MaxValue)).ToList();
        if (down.Count > 0)
            o.Add("【会波及】" + string.Join("、", down.Take(24)) + (down.Count > 24 ? $" 等 {down.Count} 处" : ""));
        if (withHowto) o.Add(Howto(ids) + Tr.ReplyLine());
        return string.Join("\n", o);
    }

    /// <summary>The files an order covers, relative to the repository: what its 【代码】 lists.</summary>
    public List<string> ScopeFiles(IEnumerable<string> ids) =>
        CodeGroups(ids).Keys.Select(FullPath).Where(f => !Path.IsPathRooted(f)).Distinct(StringComparer.Ordinal).ToList();

    public string Howto(IReadOnlyList<string> ids, Role? role = null)
    {
        // The program runs directly; only the old script needs Python in front of it.
        var exe = !ToolPath.EndsWith(".py", StringComparison.OrdinalIgnoreCase);
        var tool = exe ? $"\"{ToolPath}\"" : $"python \"{ToolPath}\"";
        // a map kept outside the code's repository has to be named, or the tool would look for docs/arch-map.json in the repo
        var inRepo = string.Equals(Path.GetFullPath(Path.Combine(Repo, "docs", "arch-map.json")), Path.GetFullPath(MapPath), StringComparison.OrdinalIgnoreCase);
        if (!inRepo) tool += $" --map \"{MapPath}\"";
        var label = ids.Count > 0 ? Label(ids).Replace(Tr.T("list-sep"), " ") : "<编号>";
        var rules = string.IsNullOrEmpty(Doc.Rules) ? "" : $"{Doc.Rules}。";
        var shellNote = exe ? "（在 PowerShell 里，命令前面加 & ）" : "";
        return "【范围】只读、只改上面【代码】里列出的文件；要动别的文件，先说明为什么。\n" +
               $"【做法】在 {Repo} 里先运行 {tool} where {label} 看这一段{shellNote}，{tool} impact 看波及范围，再读代码。{rules}" +
               $"改完运行 {tool} touched，回复里列出动到的步骤和模块编号；" + MapDuty(role) + "再用 record 记下这次改动。";
    }

    /// <summary>Who changes the map's structure: under the split it is the role that owns the map file.</summary>
    string MapDuty(Role? role)
    {
        var mapRel = Path.GetRelativePath(Repo, MapPath).Replace('\\', '/');
        var owner = Team.Roles.FirstOrDefault(r => r.Owns.Any(p => p.Equals(mapRel, StringComparison.OrdinalIgnoreCase)));
        if (role == null || owner == null || owner.Id == role.Id) return "流程变了就更新 docs/arch-map.json 并 build，";
        return $"段、步骤或接口的划分变了，在回复里写清，由{owner.Title}改地图结构（record 和 build 照常做），";
    }

    string RoleSummary(Role r) => r.Accepts != null ? $"做自己负责的部分，验收{RoleById(r.Accepts)?.Label ?? r.Accepts}的交付" : "做自己负责的部分并写交付单";

    public string BasketText(IReadOnlyList<Basket> basket)
    {
        var parts = new List<string> { $"【改动清单】{Project} 架构地图，共 {basket.Count} 条。按顺序做；每条做完说明改了什么、动到哪些编号。" };
        if (Team.Roles.Count > 0)
            parts.Add("【分工】" + string.Join("；", Team.Roles.Select(r => $"{r.Title}：{RoleSummary(r)}")) + $"；用户：{Team.User}");
        var all = new List<string>();
        int k = 1;
        foreach (var b in basket)
        {
            var ids = b.Ids.Where(Has).ToList();
            all.AddRange(ids);
            parts.Add("");
            parts.Add($"—— 第 {k++} 条 ——");
            parts.Add(b.Difference is { } difference ? $"【已批准地图差异 {difference.Key}】\n{b.Note}" :
                Brief(ids, b.Action, b.Goals, b.Note, withHowto: false));
        }
        parts.Add("");
        parts.Add(Howto(SortIds(all)) + Tr.ReplyLine());
        return string.Join("\n", parts);
    }
}

/// <summary>Reads a string field even when the map holds a number or bool there.</summary>
sealed class LooseStringConverter : JsonConverter<string>
{
    public override string? Read(ref Utf8JsonReader reader, Type t, JsonSerializerOptions o) => reader.TokenType switch
    {
        JsonTokenType.String => reader.GetString(),
        JsonTokenType.Null => null,
        JsonTokenType.StartArray or JsonTokenType.StartObject => JsonDocument.ParseValue(ref reader).RootElement.GetRawText(),
        _ => JsonDocument.ParseValue(ref reader).RootElement.GetRawText(),
    };
    public override void Write(Utf8JsonWriter w, string value, JsonSerializerOptions o) => w.WriteStringValue(value);
}

/// <summary>Reads a list of strings that may be written as a single string.</summary>
sealed class LooseStringListConverter : JsonConverter<List<string>>
{
    public override List<string> Read(ref Utf8JsonReader reader, Type t, JsonSerializerOptions o)
    {
        var list = new List<string>();
        if (reader.TokenType == JsonTokenType.String) { list.Add(reader.GetString() ?? ""); return list; }
        if (reader.TokenType == JsonTokenType.Null) return list;
        using var doc = JsonDocument.ParseValue(ref reader);
        if (doc.RootElement.ValueKind == JsonValueKind.Array)
            foreach (var e in doc.RootElement.EnumerateArray()) list.Add(MapData.Str(e));
        return list;
    }
    public override void Write(Utf8JsonWriter w, List<string> value, JsonSerializerOptions o) => JsonSerializer.Serialize(w, value);
}
