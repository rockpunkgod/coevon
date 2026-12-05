using System.Text.Json;
using System.Text.RegularExpressions;
using ArchMap.Model;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media;
using Windows.UI;

namespace ArchMap.Views;

/// <summary>One decision recorded in a map's history (opened map when TaskId is null, else a task worktree's map).</summary>
internal sealed record StepDecision(string Agent, string Question, string Answer, List<string> Options,
    List<string> Ids, string At, string? TaskId);

/// <summary>One step's live state, merged from the opened workspace's own agents and the task worktrees the map shows.</summary>
internal sealed class StepRun
{
    public string? Status;
    public StepJudgment? Failed;
    public readonly List<StepJudgment> Checks = new();
    public readonly List<string> Claims = new();
    public readonly List<(string? TaskId, string? Agent, string? At, string Text)> Progresses = new();
    public string? Test;
    public readonly List<(ActivityEvent Question, TaskActivity? Task)> Questions = new();

    static string FormatProgress((string? TaskId, string? Agent, string? At, string Text) p, bool includeScope)
    {
        var prefix = new List<string>();
        // A task is named by what it is about, never by its id; the agent by its product name.
        if (includeScope) prefix.Add(p.TaskId == null ? "本工作区" : TaskNames.Of(p.TaskId) is var named && named != p.TaskId ? $"任务「{named}」" : "一个任务");
        if (!string.IsNullOrWhiteSpace(p.Agent)) prefix.Add(ArchMap.Ui.Kit.Provider(p.Agent));
        var time = RunOverlay.ShortTime(p.At);
        if (time.Length > 0) prefix.Add(time);
        return prefix.Count == 0 ? p.Text : $"{string.Join(" · ", prefix)}：{p.Text}";
    }

    public string? Progress => Progresses.Count switch
    {
        0 => null,
        1 => FormatProgress(Progresses[0], includeScope: false),
        _ => string.Join("；", Progresses.Select(p => FormatProgress(p, includeScope: true))),
    };

    /// <summary>What the step shows: a failed or undetermined check outranks the run state.</summary>
    public string? Kind => Failed == null ? Status : Failed.Result == "无法判定" ? "undetermined" : "failed";
}

/// <summary>
/// What the views draw over the map while agents work: step states (读取、改动、待验收、退回), claims, progress, questions,
/// failed checks, test colours and pending map proposals. The sources are the opened map's own events (agents connected over
/// MCP, such as Cursor) and each task worktree's; the board's filter picks which. Also carries the dispatch preview's reach.
/// </summary>
internal static class RunOverlay
{
    public const string Main = "@main";

    /// <summary>null: the opened workspace and every open task; Main: only the opened workspace's own agents; else one task id.</summary>
    public static string? Filter { get; private set; }

    /// <summary>What an open dispatch preview reaches; null while no preview is open.</summary>
    public static HashSet<string>? Preview { get; private set; }

    public static event Action? Changed;

    /// <summary>A fresh reading of a map's activity, as the engine printed it, for whoever else needs the same facts.</summary>
    public static event Action<MapData, string>? Read;

    /// <summary>Fired right after a pending question is written into map history (mapPath, step ids, confirmation text).</summary>
    public static event Action<string, IReadOnlyList<string>, string>? Answered;

    /// <summary>Fired right after a pending map proposal is approved or rejected (mapPath, mounted steps, confirmation text).</summary>
    public static event Action<string, IReadOnlyList<string>, string>? ProposalReviewed;

    /// <summary>Fired when a proposal's in-progress edits or deletions change (proposalId, source token).</summary>
    public static event Action<string, object?>? ProposalDraftChanged;

    static readonly Dictionary<string, List<ProposalItem>> proposalDrafts = new(StringComparer.Ordinal);

    public static long DraftGeneration { get; private set; }

    public static void NotifyAnswered(string mapPath, IReadOnlyList<string> steps, string message) =>
        Answered?.Invoke(mapPath, steps, message);

    public static void NotifyProposalReviewed(string mapPath, IReadOnlyList<string> steps, string message) =>
        ProposalReviewed?.Invoke(mapPath, steps, message);

    static List<ProposalItem> CloneItems(IReadOnlyList<ProposalItem> items) =>
        JsonSerializer.Deserialize<List<ProposalItem>>(JsonSerializer.Serialize(items, MapData.JsonOptions), MapData.JsonOptions)
            ?? new List<ProposalItem>();

    /// <summary>The proposal's current items, including any unapproved edits or deletions made in the UI.</summary>
    public static List<ProposalItem> ProposalItems(ActivityEvent proposal) =>
        proposalDrafts.TryGetValue(proposal.Id, out var draft) ? CloneItems(draft) : Items(proposal);

    public static bool HasProposalDraft(string proposalId) => proposalDrafts.ContainsKey(proposalId);

    public static void SetProposalDraft(string proposalId, IReadOnlyList<ProposalItem>? items, object? source = null)
    {
        if (items == null)
        {
            if (!proposalDrafts.Remove(proposalId)) return;
        }
        else proposalDrafts[proposalId] = CloneItems(items);
        DraftGeneration++;
        ProposalDraftChanged?.Invoke(proposalId, source);
        Changed?.Invoke();
    }

    public static void ClearProposalDrafts()
    {
        if (proposalDrafts.Count == 0) return;
        proposalDrafts.Clear();
        DraftGeneration++;
        Changed?.Invoke();
    }

    public static void SetFilter(string? filter)
    {
        if (filter == Filter) return;
        Filter = filter;
        Changed?.Invoke();
    }

    public static void SetPreview(IEnumerable<string>? ids)
    {
        Preview = ids?.ToHashSet();
        Marks = null;
        Changed?.Invoke();
    }

    public const string MarkDone = "计划内，已动到", MarkPlanned = "计划要动，未动到", MarkExtra = "计划外动到";

    /// <summary>
    /// The open task's steps marked on the map, each with what it is: planned and changed, planned but not changed, or changed
    /// outside the plan. They stay bright like a preview. Null while nothing is marked.
    /// </summary>
    public static IReadOnlyDictionary<string, string>? Marks { get; private set; }

    public static void SetMarks(IReadOnlyDictionary<string, string>? marks)
    {
        Marks = marks is { Count: > 0 } ? marks : null;
        Preview = Marks?.Keys.ToHashSet();
        Changed?.Invoke();
    }

    public static string? Mark(string id) => Marks?.GetValueOrDefault(id);

    /// <summary>Reads the overlay now so an action (answer, proposal review, evidence or test import) shows on the map at once.</summary>
    public static async Task RefreshAsync(MapData map)
    {
        try
        {
            var json = await Engine.RunAsync(map.MapPath, ["--repo", map.Repo, "overlay"], CancellationToken.None);
            if (JsonSerializer.Deserialize<ActivitySnapshot>(json, MapData.JsonOptions) is { } snap)
            {
                map.Overlay.Update(snap);
                Read?.Invoke(map, json);
            }
        }
        catch (Exception) { }
    }

    /// <summary>A task still waiting on someone: running, or returned for a redo.</summary>
    public static bool Open(TaskActivity t) => t.Status is "running" or "returned";

    public static IEnumerable<(ActivitySnapshot Snapshot, TaskActivity? Task)> Sources(MapData d)
    {
        var current = d.Overlay.Current;
        if (Filter is null or Main) yield return (current, null);
        if (Filter == Main) yield break;
        foreach (var t in current.Tasks)
            if (t.Overlay != null && (Filter == null ? Open(t) : t.Id == Filter)) yield return (t.Overlay, t);
    }

    static int Rank(string? status) => status switch { "returned" => 4, "modified" => 3, "pending" => 2, "reading" => 1, _ => 0 };

    static int FailureRank(StepJudgment? j) => j?.Result switch { "不通过" => 2, null or "通过" => 0, _ => 1 };

    public static Dictionary<string, StepRun> Steps(MapData d)
    {
        var result = new Dictionary<string, StepRun>();
        StepRun At(string id) => result.TryGetValue(id, out var r) ? r : (result[id] = new StepRun());
        // a task's tests describe its own worktree: shown only when the map shows that task alone
        var taskTests = Filter is not (null or Main);
        foreach (var (snapshot, task) in Sources(d))
        {
            foreach (var (id, s) in snapshot.Steps)
            {
                if (!d.IsStep(id)) continue;
                var r = At(id);
                if (Rank(s.Status) > Rank(r.Status)) r.Status = s.Status;
                foreach (var j in s.Judgments.Values)
                    if (FailureRank(j) > FailureRank(r.Failed)) r.Failed = j;
                if (FailureRank(s.Verdict) > FailureRank(r.Failed)) r.Failed = s.Verdict;
                r.Checks.AddRange(s.Judgments.Values);
                foreach (var agent in s.Claims.OrderByDescending(kv => kv.Value, StringComparer.Ordinal).Select(kv => kv.Key))
                    r.Claims.Add(task == null ? $"{agent} · 本工作区" : $"{agent} · 任务「{TaskNames.Of(task.Id)}」");
                if (!string.IsNullOrEmpty(s.Progress)) r.Progresses.Add((task?.Id, s.ProgressAgent, s.ProgressAt, s.Progress));
            }
            foreach (var q in snapshot.Questions)
                foreach (var id in Strings(q.Data, "steps"))
                    if (d.IsStep(id)) At(id).Questions.Add((q, task));
            if ((task == null) != taskTests)
                foreach (var (id, test) in snapshot.Tests)
                    if (d.IsStep(id) && test is "green" or "red" or "stale") At(id).Test = test;
        }
        return result;
    }

    /// <summary>Map proposals still waiting for a decision, each with the task it was made in (null: the opened workspace).</summary>
    public static List<(ActivityEvent Proposal, TaskActivity? Task)> Proposals(MapData d, bool all)
    {
        var current = d.Overlay.Current;
        var list = new List<(ActivityEvent Proposal, TaskActivity? Task)>();
        if (all || Filter is null or Main)
            list.AddRange(current.Proposals.Where(p => p.Kind == "proposal").Select(p => (p, (TaskActivity?)null)));
        foreach (var t in current.Tasks)
            if (t.Overlay != null && (all || (Filter == null ? Open(t) : t.Id == Filter)))
                list.AddRange(t.Overlay.Proposals.Where(p => p.Kind == "proposal").Select(p => (p, (TaskActivity?)t)));
        return list;
    }

    /// <summary>Evidence kept on a module, newest first, from the opened workspace and the tasks the board's filter shows.</summary>
    public static List<(ActivityEvent Row, TaskActivity? Task)> Evidence(MapData d, string moduleId)
    {
        var list = new List<(ActivityEvent Row, TaskActivity? Task)>();
        foreach (var (snapshot, task) in Sources(d))
            if (snapshot.ModuleEvidence.TryGetValue(moduleId, out var rows))
                foreach (var row in rows) list.Add((row, task));
        return list.Select((item, index) => (item, index))
            .OrderByDescending(x => DateTimeOffset.TryParse(x.item.Row.At, out var t) ? t : DateTimeOffset.MinValue)
            .ThenByDescending(x => x.index)
            .Select(x => x.item)
            .ToList();
    }

    public static List<ProposalItem> Items(ActivityEvent proposal)
    {
        try
        {
            return proposal.Data.ValueKind == JsonValueKind.Object && proposal.Data.TryGetProperty("items", out var items)
                ? items.Deserialize<List<ProposalItem>>(MapData.JsonOptions) ?? new List<ProposalItem>() : new List<ProposalItem>();
        }
        catch (JsonException) { return new List<ProposalItem>(); }
    }

    /// <summary>The map a question or proposal was raised on: the opened map, or its task worktree's map read fresh.</summary>
    public static async Task<MapData> MapOf(MapData opened, TaskActivity? task) =>
        task == null ? opened : await Engine.LoadAsync(task.Map, CancellationToken.None, task.Repo);

    static readonly Dictionary<string, (long Ticks, long Length, List<StepDecision> Rows)> decisionCache = new(StringComparer.OrdinalIgnoreCase);

    static string DecisionKey(StepDecision d) =>
        string.Join("\0", d.At, d.Agent, d.Question, d.Answer, string.Join(",", d.Ids));

    static List<StepDecision> ReadTaskDecisions(string mapPath, string taskId)
    {
        try
        {
            var info = new FileInfo(mapPath);
            if (!info.Exists) return new List<StepDecision>();
            var ticks = info.LastWriteTimeUtc.Ticks;
            var length = info.Length;
            if (decisionCache.TryGetValue(mapPath, out var cached) && cached.Ticks == ticks && cached.Length == length)
                return cached.Rows;
            using var doc = JsonDocument.Parse(File.ReadAllText(mapPath));
            var rows = new List<StepDecision>();
            if (doc.RootElement.ValueKind == JsonValueKind.Object &&
                doc.RootElement.TryGetProperty("history", out var history) &&
                history.ValueKind == JsonValueKind.Array)
            {
                foreach (var e in history.EnumerateArray())
                {
                    if (Text(e, "kind") != "decision") continue;
                    rows.Add(new StepDecision(Text(e, "agent"), Text(e, "question"), Text(e, "answer"),
                        Strings(e, "options"), Strings(e, "ids"), Text(e, "at"), taskId));
                }
            }
            decisionCache[mapPath] = (ticks, length, rows);
            return rows;
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or JsonException)
        {
            return new List<StepDecision>();
        }
    }

    /// <summary>Historical decisions for a step: from the opened map's history plus any newer decisions in the active tasks' maps.</summary>
    public static List<StepDecision> Decisions(MapData d, string stepId)
    {
        var list = new List<StepDecision>();
        var seen = new HashSet<string>(StringComparer.Ordinal);
        foreach (var h in d.Doc.History)
        {
            if (h.Kind != "decision" || !h.Ids.Contains(stepId)) continue;
            var row = new StepDecision(h.Agent ?? "", h.Question ?? "", h.Answer ?? "", h.Options, h.Ids, h.At ?? "", null);
            if (seen.Add(DecisionKey(row))) list.Add(row);
        }
        foreach (var (_, task) in Sources(d))
        {
            if (task == null) continue;
            foreach (var row in ReadTaskDecisions(task.Map, task.Id))
                if (row.Ids.Contains(stepId) && seen.Add(DecisionKey(row))) list.Add(row);
        }
        return list.Select((item, index) => (item, index))
            .OrderByDescending(x => DateTimeOffset.TryParse(x.item.At, out var t) ? t : DateTimeOffset.MinValue)
            .ThenByDescending(x => x.index)
            .Select(x => x.item)
            .ToList();
    }

    public static List<string> Strings(JsonElement data, string key) =>
        data.ValueKind == JsonValueKind.Object && data.TryGetProperty(key, out var v) && v.ValueKind == JsonValueKind.Array
            ? v.EnumerateArray().Where(e => e.ValueKind == JsonValueKind.String).Select(e => e.GetString() ?? "").ToList()
            : new List<string>();

    public static string Text(JsonElement data, string key) =>
        data.ValueKind == JsonValueKind.Object && data.TryGetProperty(key, out var v) && v.ValueKind == JsonValueKind.String
            ? v.GetString() ?? "" : "";

    // ------------------------------------------------------------------ words, icons and colours

    public static string Label(string? kind) => kind switch
    {
        "reading" => "读取", "modified" => "改动", "pending" => "待验收", "returned" => "退回", "failed" => "不通过", "undetermined" => "无法判定", _ => "",
    };

    public static string Glyph(string? kind) => kind switch
    {
        "reading" => "", "modified" => "", "pending" => "", "returned" => "", "failed" => "", "undetermined" => "", _ => "",
    };

    public static string TestLabel(string? test) => test switch { "green" => "测试通过", "red" => "测试失败", "stale" => "测试过期", _ => "" };

    public static string TestGlyph(string? test) => test switch { "green" => "", "red" => "", "stale" => "", _ => "" };

    public static string StatusText(string status) => status switch
    {
        "running" => "运行中", "waiting" => "等待中", "returned" => "退回待重做", "accepted" => "已通过验收",
        "completed" => "已完成", "finished" => "执行完，没有结论",
        "stopped" => "已停止", "failed" => "失败", "merged" => "已合入", _ => status,
    };

    public static string AgentStatusKey(string? status) => (status ?? "").Trim().ToLowerInvariant() switch
    {
        "running" => "running",
        "failed" or "error" or "stopped" or "cancelled" or "canceled" => "failed",
        "completed" or "done" or "accepted" or "passed" or "finished" or "merged" => "completed",
        _ => "waiting",
    };

    public static string AgentStatusText(string? status) => AgentStatusKey(status) switch
    {
        "running" => "运行",
        "failed" => "失败",
        "completed" => "完成",
        _ => "等待",
    };

    public static string AgentStatusTone(string? status) => AgentStatusKey(status) switch
    {
        "running" => "reading",
        "failed" => "failed",
        "completed" => "green",
        _ => "stale",
    };

    public static string AgentStatusGlyph(string? status) => AgentStatusKey(status) switch
    {
        "running" => "\uE768",
        "failed" => "\uE711",
        "completed" => "\uE73E",
        _ => "\uE823",
    };

    public static string ShortTime(string? at)
    {
        if (string.IsNullOrWhiteSpace(at)) return "";
        return DateTimeOffset.TryParse(at, out var parsed)
            ? parsed.ToLocalTime().ToString("MM-dd HH:mm:ss")
            : at.Trim();
    }

    public static string PhaseText(string phase) => phase switch { "created" => "已创建", "" => "—", _ => phase };

    public static Color Tone(string kind, bool dark) => kind switch
    {
        "reading" => dark ? C(0x60, 0xCD, 0xFF) : C(0x00, 0x5F, 0xB8),
        "modified" => dark ? C(0xF7, 0xA8, 0x5C) : C(0xBC, 0x5A, 0x00),
        "pending" => dark ? C(0xB9, 0x9C, 0xF8) : C(0x6B, 0x45, 0xC9),
        "returned" or "failed" or "undetermined" or "red" => dark ? C(0xFF, 0x99, 0xA4) : C(0xC4, 0x2B, 0x1C),
        "green" => dark ? C(0x6C, 0xCB, 0x5F) : C(0x0F, 0x7B, 0x0F),
        "stale" or "question" => dark ? C(0xFC, 0xE1, 0x00) : C(0x9D, 0x5D, 0x00),
        "proposal" => dark ? C(0x5E, 0xD6, 0xB4) : C(0x0B, 0x7A, 0x63),
        _ => dark ? C(0xFF, 0xFF, 0xFF) : C(0x00, 0x00, 0x00),
    };

    public static SolidColorBrush Brush(string kind, ElementTheme theme) => new(Tone(kind, theme == ElementTheme.Dark));

    /// <summary>Text on a filled badge of that tone: the dark theme's tones are light, the light theme's are dark.</summary>
    public static SolidColorBrush OnTone(ElementTheme theme) =>
        new(theme == ElementTheme.Dark ? C(0x00, 0x00, 0x00) : C(0xFF, 0xFF, 0xFF));

    static Color C(byte r, byte g, byte b) => Color.FromArgb(0xFF, r, g, b);

    // ------------------------------------------------------------------ acceptance criteria and checks

    /// <summary>The four kinds of criteria a step can carry (map_edit.LABELS).</summary>
    public static readonly (string Key, string Label, string Hint)[] Criteria =
    {
        ("io", "输入输出", "收什么、交出什么，格式和边界"),
        ("invariants", "不变量", "任何时候都必须成立的条件"),
        ("budget", "性能预算", "耗时、内存、调用次数的上限"),
        ("red_lines", "红线", "绝对不能做的事"),
    };

    public static string CriterionLabel(string key) => Criteria.FirstOrDefault(c => c.Key == key).Label ?? key;

    /// <summary>An acceptance check key as people read it: A1/io, A1 (the general standard) or diff/KEY.</summary>
    public static string CheckLabel(string key)
    {
        if (key.StartsWith("diff/", StringComparison.Ordinal)) return "已批准差异 " + key[5..];
        var slash = key.IndexOf('/');
        return slash < 0 ? $"{key} · 通用交付标准" : $"{key[..slash]} · {CriterionLabel(key[(slash + 1)..])}";
    }

    // ------------------------------------------------------------------ map proposals

    public static string? Field(ProposalItem i, string key) =>
        i.Fields.TryGetValue(key, out var v) && v.ValueKind == JsonValueKind.String ? v.GetString() : null;

    public static bool Flag(ProposalItem i, string key) => i.Fields.TryGetValue(key, out var v) && v.ValueKind == JsonValueKind.True;

    static bool Truthy(ProposalItem i, string key) =>
        i.Fields.TryGetValue(key, out var v) && v.ValueKind switch
        {
            JsonValueKind.False or JsonValueKind.Null or JsonValueKind.Undefined => false,
            JsonValueKind.Number => v.TryGetDouble(out var n) && n != 0,
            JsonValueKind.String => !string.IsNullOrEmpty(v.GetString()),
            JsonValueKind.Array => v.GetArrayLength() > 0,
            JsonValueKind.Object => v.EnumerateObject().MoveNext(),
            _ => true,
        };

    public static List<string> FieldList(ProposalItem i, string key) =>
        i.Fields.TryGetValue(key, out var v) && v.ValueKind == JsonValueKind.Array
            ? v.EnumerateArray().Select(e => e.ValueKind == JsonValueKind.String ? e.GetString() ?? "" : "").ToList()
            : new List<string>();

    static readonly HashSet<string> StringFields = new(StringComparer.Ordinal)
    {
        "stage", "title", "what", "name", "kind", "group", "destination", "from", "to", "label",
    };

    static readonly HashSet<string> ListFields = new(StringComparer.Ordinal)
    {
        "modules", "via", "depends_on",
    };

    /// <summary>Whether an item has an unknown op, unknown fields or malformed value types and should open directly in JSON mode.</summary>
    public static bool NeedsJsonEditor(ProposalItem i)
    {
        var op = i.Op ?? "";
        if (!OpFields.TryGetValue(op, out var allowed)) return true;
        if (i.Id != null && !allowed.Contains("id")) return true;
        if (i.Code != null && !allowed.Contains("code")) return true;
        foreach (var (k, v) in i.Fields)
        {
            if (!allowed.Contains(k) && k != "depends_on") return true;
            if (StringFields.Contains(k) && v.ValueKind != JsonValueKind.String) return true;
            if (ListFields.Contains(k) && BadStringList(i, k, out _)) return true;
            if (k == "remove" && v.ValueKind is not (JsonValueKind.True or JsonValueKind.False)) return true;
        }
        if (op == "flow" && Field(i, "group") is not ("links" or "loops" or "handoff")) return true;
        if (op == "flow" && Field(i, "group") == "handoff" && (i.Fields.ContainsKey("to") || Truthy(i, "remove"))) return true;
        return false;
    }

    public static int ProposalVersion(ActivityEvent p) =>
        p.Data.ValueKind == JsonValueKind.Object && p.Data.TryGetProperty("version", out var v) &&
        v.ValueKind == JsonValueKind.Number && v.TryGetInt32(out var n) && n > 0 ? n : 0;

    public static string Describe(ProposalItem i) => i.Op switch
    {
        "add_step" => $"新步骤 {i.Id}（{Field(i, "stage")} 段）：{Field(i, "title")}",
        "add_module" => $"新接口模块 {i.Id}：{Field(i, "name")}",
        "retire" => $"退役步骤 {i.Id}，去向 {Field(i, "destination")}",
        "flow" when Field(i, "group") == "handoff" => $"{Field(i, "from")} 段的交接改为：{Field(i, "label")}",
        "flow" => $"{(Flag(i, "remove") ? "删除" : "新增")}{(Field(i, "group") == "loops" ? "回环" : "跳转")} {Field(i, "from")} → {Field(i, "to")}"
                  + (Field(i, "label") is { Length: > 0 } label ? $"：{label}" : ""),
        _ => $"{i.Op} {i.Id}",
    };

    public static string ProposalDetail(ProposalItem i)
    {
        var bits = new List<string>();
        if (Field(i, "kind") is { Length: > 0 } kind) bits.Add($"类型 {kind}");
        if (Field(i, "group") is { Length: > 0 } group && i.Op == "add_module") bits.Add($"分组 {group}");
        if (Field(i, "what") is { Length: > 0 } what) bits.Add(what.Trim());
        if (i.Code is { Count: > 0 } code) bits.Add("代码 " + string.Join("、", code.Take(3)) + (code.Count > 3 ? $" 等 {code.Count} 处" : ""));
        var mods = FieldList(i, "modules");
        if (mods.Count > 0) bits.Add("模块 " + string.Join("、", mods));
        var via = FieldList(i, "via");
        if (via.Count > 0) bits.Add("经由 " + string.Join("、", via));
        var deps = FieldList(i, "depends_on");
        if (deps.Count > 0) bits.Add("依赖 " + string.Join("、", deps));
        return string.Join(" · ", bits);
    }

    static readonly Dictionary<string, string[]> OpFields = new()
    {
        ["add_step"] = new[] { "id", "stage", "title", "what", "code", "modules" },
        ["add_module"] = new[] { "id", "name", "kind", "group", "what", "code", "via" },
        ["retire"] = new[] { "id", "destination" },
        ["flow"] = new[] { "group", "from", "to", "label", "remove" },
    };

    static readonly Regex ModuleId = new(@"^[a-z0-9][a-z0-9-]*\z");

    public static bool ProposalTouches(ActivityEvent proposal, string id)
    {
        if (Strings(proposal.Data, "steps").Contains(id)) return true;
        bool Touches(IEnumerable<ProposalItem> items)
        {
            foreach (var i in items)
            {
                if (i.Id == id || Field(i, "from") == id || Field(i, "to") == id || Field(i, "destination") == id) return true;
                if (FieldList(i, "via").Contains(id) || FieldList(i, "modules").Any(r => r.Split(':')[0] == id)) return true;
            }
            return false;
        }
        return Touches(Items(proposal)) || (proposalDrafts.TryGetValue(proposal.Id, out var draft) && Touches(draft));
    }

    public static List<string> ProposalRelatedIds(ActivityEvent proposal, IReadOnlyList<ProposalItem> items)
    {
        var ids = new HashSet<string>(Strings(proposal.Data, "steps"), StringComparer.Ordinal);
        void Collect(IEnumerable<ProposalItem> list)
        {
            foreach (var i in list)
            {
                if (!string.IsNullOrWhiteSpace(i.Id)) ids.Add(i.Id!);
                foreach (var k in new[] { "from", "to", "destination" })
                    if (Field(i, k) is { Length: > 0 } v) ids.Add(v);
                foreach (var v in FieldList(i, "via"))
                    if (!string.IsNullOrWhiteSpace(v)) ids.Add(v);
                foreach (var m in FieldList(i, "modules"))
                    if (m.Split(':')[0] is { Length: > 0 } mod) ids.Add(mod);
            }
        }
        Collect(Items(proposal));
        Collect(items);
        return ids.ToList();
    }

    static bool BadStringList(ProposalItem i, string key, out List<string> values)
    {
        values = new List<string>();
        if (!i.Fields.TryGetValue(key, out var v)) return false;
        if (v.ValueKind != JsonValueKind.Array) return true;
        foreach (var e in v.EnumerateArray())
        {
            if (e.ValueKind != JsonValueKind.String || string.IsNullOrWhiteSpace(e.GetString())) return true;
            values.Add(e.GetString()!.Trim());
        }
        return false;
    }

    static readonly Dictionary<string, (long Ticks, long Length, HashSet<string> Ids)> retiredCache = new(StringComparer.OrdinalIgnoreCase);

    static HashSet<string> Retired(MapData d)
    {
        try
        {
            var info = new FileInfo(d.MapPath);
            if (!info.Exists) return new HashSet<string>();
            var ticks = info.LastWriteTimeUtc.Ticks;
            var length = info.Length;
            if (retiredCache.TryGetValue(d.MapPath, out var cached) && cached.Ticks == ticks && cached.Length == length)
                return cached.Ids;
            using var doc = JsonDocument.Parse(File.ReadAllText(d.MapPath));
            var ids = doc.RootElement.ValueKind == JsonValueKind.Object && doc.RootElement.TryGetProperty("retired", out var r) &&
                r.ValueKind == JsonValueKind.Object
                ? r.EnumerateObject().Select(p => p.Name).ToHashSet()
                : new HashSet<string>();
            retiredCache[d.MapPath] = (ticks, length, ids);
            return ids;
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or JsonException) { }
        return new HashSet<string>();
    }

    /// <summary>
    /// The checks archmap runs before it approves a proposal (map_proposal.validate), so the approve button can stay off and
    /// say why: repeated keys, ids already used or retired, references to differences, steps or modules that do not exist.
    /// </summary>
    public static List<string> Validate(MapData d, IReadOnlyList<ProposalItem> items)
    {
        var problems = new List<string>();
        if (items.Count == 0)
        {
            problems.Add("提案至少需要一条差异");
            return problems;
        }
        var stages = d.Stages.Select(s => s.Id).ToHashSet();
        var steps = d.Nodes.Select(n => n.Id).ToHashSet();
        var modules = d.Modules.Select(m => m.Id).ToHashSet();
        var known = stages.Concat(steps).Concat(modules).ToHashSet();
        var reserved = known.Concat(Retired(d)).ToHashSet();
        var keys = new HashSet<string>();
        var retired = new HashSet<string>();
        var slots = new HashSet<(string, string, string?)>();
        foreach (var i in items)
        {
            var rawKey = i.Key ?? "";
            var key = rawKey.Trim();
            if (key.Length == 0) { problems.Add("有一条差异没有编号"); continue; }
            if (key != rawKey) problems.Add($"差异编号 {key} 含有首尾空格");
            if (!keys.Add(key)) { problems.Add($"重复差异编号 {key}"); continue; }
            var op = i.Op ?? "";
            if (!OpFields.TryGetValue(op, out var allowed)) { problems.Add($"改动 {key} 里的操作“{op}”认不出来"); continue; }
            var present = new List<string>(i.Fields.Keys);
            if (i.Id != null) present.Add("id");
            if (i.Code != null) present.Add("code");
            var unknown = present.Where(f => !allowed.Contains(f) && f != "depends_on").ToList();
            if (unknown.Count > 0) { problems.Add($"改动 {key} 里有认不出的内容：{string.Join("、", unknown)}"); continue; }
            if (op is "add_step" or "add_module")
            {
                var id = i.Id ?? "";
                if (id.Trim().Length == 0) { problems.Add($"差异 {key} 缺少编号 id"); continue; }
                if (id.Trim() != id) problems.Add($"差异 {key} 的编号含有首尾空格");
                if (reserved.Contains(id)) { problems.Add($"差异 {key}：{id} 已使用或已退役"); continue; }
                if (op == "add_step")
                {
                    var stage = Field(i, "stage");
                    if (stage == null || !stages.Contains(stage) || !Regex.IsMatch(id, "^" + Regex.Escape(stage) + @"\d+[a-z]?\z"))
                        problems.Add($"差异 {key}：无效的段或步骤编号 {id}");
                    if (string.IsNullOrWhiteSpace(Field(i, "title"))) problems.Add($"差异 {key} 缺少标题 title");
                    if (string.IsNullOrWhiteSpace(Field(i, "what"))) problems.Add($"差异 {key} 缺少说明 what");
                    if (i.Code is not { Count: > 0 }) problems.Add($"差异 {key}：新步骤需要代码位置");
                }
                else
                {
                    if (!ModuleId.IsMatch(id)) problems.Add($"差异 {key}：无效的模块编号 {id}");
                    if (string.IsNullOrWhiteSpace(Field(i, "name"))) problems.Add($"差异 {key} 缺少名称 name");
                    modules.Add(id);
                }
                foreach (var reference in i.Code ?? new List<string>())
                {
                    if (string.IsNullOrWhiteSpace(reference)) { problems.Add($"差异 {key}：代码位置不能为空"); continue; }
                    var file = MapData.SplitAnchor(reference).File.Replace('\\', '/');
                    if (file.Length == 0 || Path.IsPathRooted(file) || file.Split('/').Contains(".."))
                        problems.Add($"差异 {key}：代码位置应在源码根内（{reference}）");
                }
                reserved.Add(id);
                known.Add(id);
            }
            else if (op == "retire")
            {
                var id = i.Id ?? "";
                if (string.IsNullOrWhiteSpace(id)) problems.Add($"差异 {key} 缺少要退役的步骤编号 id");
                else if (!steps.Contains(id) || !retired.Add(id)) problems.Add($"差异 {key}：步骤 {id} 不能退役");
            }
            else
            {
                var group = Field(i, "group");
                var from = Field(i, "from");
                var to = Field(i, "to");
                if (group == "handoff")
                {
                    if (from == null || !stages.Contains(from) || i.Fields.ContainsKey("to") || Truthy(i, "remove"))
                        problems.Add($"差异 {key}：交接引用不存在的段");
                    if (string.IsNullOrWhiteSpace(Field(i, "label"))) problems.Add($"差异 {key} 缺少交接内容 label");
                }
                else if (group is "links" or "loops")
                {
                    if (string.IsNullOrWhiteSpace(from) || string.IsNullOrWhiteSpace(to)) problems.Add($"差异 {key} 缺少流向两端 from、to");
                    if (i.Fields.TryGetValue("remove", out var remove) && remove.ValueKind is not (JsonValueKind.True or JsonValueKind.False))
                        problems.Add($"差异 {key}：remove 需要是或否");
                }
                else
                {
                    problems.Add($"差异 {key}：未知的流向种类 {group}");
                    continue;
                }
                if (!slots.Add((group!, from ?? "", to))) problems.Add($"差异 {key}：多条差异修改同一流向");
            }
        }
        var active = known.Except(retired).ToHashSet();
        foreach (var i in items)
        {
            var key = i.Key ?? "";
            if (BadStringList(i, "depends_on", out var deps)) problems.Add($"差异 {key}：depends_on 需要非空文字列表");
            else if (deps.Any(k => !keys.Contains(k))) problems.Add($"差异 {key} 引用的差异不存在");
            if (i.Op == "retire" && (Field(i, "destination") is not { } destination || !active.Contains(destination)))
                problems.Add($"差异 {key}：退役去向不存在或已退役");
            if (BadStringList(i, "via", out var via)) problems.Add($"差异 {key}：via 需要非空文字列表");
            if (BadStringList(i, "modules", out var mods)) problems.Add($"差异 {key}：modules 需要非空文字列表");
            var refs = via.Concat(mods.Select(r => r.Split(':')[0]));
            if (refs.Any(r => !modules.Contains(r))) problems.Add($"差异 {key} 引用的接口模块不存在");
            if (i.Op != "flow") continue;
            var removing = Flag(i, "remove");
            var ends = new[] { Field(i, "from"), Field(i, "to") }.OfType<string>();
            if (ends.Any(e => !(removing ? known : active).Contains(e))) problems.Add($"差异 {key}：流向引用不存在或已退役的对象");
            var edges = Field(i, "group") switch { "links" => d.Doc.Links, "loops" => d.Doc.Loops, _ => new List<FlowRef>() };
            if (removing && !edges.Any(e => e.From == Field(i, "from") && e.To == Field(i, "to")))
                problems.Add($"差异 {key}：要删除的流向不存在");
        }
        return problems.Distinct().ToList();
    }
}
