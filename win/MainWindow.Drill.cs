using ArchMap.Ui;
using System.Text.Json;
using System.Text.Json.Nodes;
using ArchMap.Model;
using ArchMap.Views;
using Microsoft.UI.Xaml;

namespace ArchMap;

/// <summary>
/// Going below the map. The window keeps the path the person took (a step, a stage, a file, an interface, then functions)
/// and sends it whole; the host answers with the last layer. The full map is the start of every path, and leaving the page
/// or opening another project leaves the path where it belongs.
/// </summary>
public sealed partial class MainWindow
{
    readonly List<JsonObject> drillPath = [];
    DrillView drill = null!;
    string? drillMap;

    bool Drilling => drillPath.Count > 0;

    public JsonElement? DrillLayer => Drilling && view == "graph" ? drill.Layer : null;

    public bool Inside(string id) =>
        Drilling && view == "graph" && (string?)drillPath[^1]["kind"] is "step" or "module" && (string?)drillPath[^1]["id"] == id;

    void InitDrill()
    {
        drill = new DrillView(this) { Visibility = Visibility.Collapsed, Margin = new Thickness(8, 0, 0, 0) };
        PageHost.Children.Add(drill);
    }

    /// <summary>From the map: into a step, a stage ("stage:A") or an interface, as a new path; or one layer further.</summary>
    public void Enter(string id, bool further = false)
    {
        var d = Data;
        if (d == null) return;
        JsonObject? target = id.StartsWith("stage:", StringComparison.Ordinal) ? new() { ["kind"] = "stage", ["id"] = id[6..] }
            : d.IsStep(id) ? new() { ["kind"] = "step", ["id"] = id }
            : d.IsMod(id) ? Module(d, id)
            : null;
        if (target == null) return;
        if (!further) drillPath.Clear();
        DrillInto(target);
    }

    static string Str(JsonElement e, string name) =>
        e.ValueKind == JsonValueKind.Object && e.TryGetProperty(name, out var v) && v.ValueKind == JsonValueKind.String ? v.GetString() ?? "" : "";
    static int Int(JsonElement e, string name) =>
        e.ValueKind == JsonValueKind.Object && e.TryGetProperty(name, out var v) && v.ValueKind == JsonValueKind.Number ? v.GetInt32() : 0;

    /// <summary>The steps a function belongs to; one not on the map goes with the step its path started from.</summary>
    List<string> FunctionSteps(JsonElement f)
    {
        var steps = f.TryGetProperty("steps", out var s) ? s.EnumerateArray().Select(x => x.GetString() ?? "").Where(x => x.Length > 0).ToList() : [];
        if (steps.Count == 0 && drillPath.FirstOrDefault() is { } first && (string?)first["kind"] == "step" && (string?)first["id"] is { } id)
            steps.Add(id);
        return steps.Where(id => Data?.IsStep(id) == true).ToList();
    }

    static string Lines(JsonElement f) =>
        Int(f, "endLine") > Int(f, "line") ? Tr.T("drillin-lines", ("int", Int(f, "line")), ("int2", Int(f, "endLine"))) : Tr.T("drillin-line", ("int", Int(f, "line")));

    public async Task AskAboutFunction(JsonElement f)
    {
        if (Data == null || askingAbout) return;
        // A reply being written keeps its conversation as it is.
        if (Host.Get<ChatState>("chat") is { Live: not null })
        {
            ShowMessage(Tr.T("drillin-reply-being-written-ask"));
            OpenChat();
            return;
        }
        var steps = FunctionSteps(f);
        if (steps.Count > 0)
        {
            Select(steps);
            await AskAbout("Ask");
        }
        else OpenChat("Ask");
        await Ask("chatContext", new { addFile = Str(f, "file") });
        await Ask("chatDraft", new { text = Tr.T("drillin-about-function", ("str", Str(f, "short")), ("str2", Str(f, "file")), ("lines", Lines(f))) });
        chat.FocusInput();
    }

    /// <summary>
    /// A change order that names the function: where it is, what calls it and what it calls, then the step's own order
    /// when it belongs to one. It goes to any agent: Claude Code in a terminal, the Codex app, Cursor.
    /// </summary>
    public void CopyFunctionBrief(JsonElement layer)
    {
        var d = Data;
        if (d == null || !layer.TryGetProperty("function", out var f)) return;
        // A side of the layer lists functions alone or in groups; either way, their short names.
        IEnumerable<string> Names(JsonElement side, params string[] lists)
        {
            foreach (var list in lists)
            {
                if (side.ValueKind != JsonValueKind.Object || !side.TryGetProperty(list, out var l) || l.ValueKind != JsonValueKind.Array) continue;
                foreach (var g in l.EnumerateArray())
                {
                    var members = g.TryGetProperty("functions", out var fs) && fs.ValueKind == JsonValueKind.Array ? fs.EnumerateArray().ToList() : [g];
                    foreach (var x in members)
                        if (Str(x, "short") is { Length: > 0 } n) yield return n;
                }
            }
        }
        string Said(IEnumerable<string> names)
        {
            var all = names.Distinct().ToList();
            return all.Count == 0 ? "没有" : string.Join("、", all.Take(10)) + (all.Count > 10 ? $" 等 {all.Count} 个" : "");
        }
        var callers = layer.TryGetProperty("callers", out var c) ? c : default;
        var callees = layer.TryGetProperty("callees", out var e) ? e : default;
        var fn = new List<string>
        {
            $"【函数】{Str(f, "name")}（{Str(f, "file")} {Lines(f)}）",
            $"【谁调用它】{Said(Names(callers, "groups", "tests"))}",
            $"【它调用的】{Said(Names(callees, "groups", "common"))}",
        };
        var steps = FunctionSteps(f);
        string text;
        if (steps.Count > 0)
        {
            var lines = d.Brief(steps, State.Action, State.Goals, State.Note).Split('\n').ToList();
            // After the place and its list of steps, before the action.
            var at = lines.FindIndex(1, l => l.StartsWith('【'));
            lines.InsertRange(at < 0 ? lines.Count : at, fn);
            text = string.Join("\n", lines);
        }
        else
        {
            var action = MapData.Actions.FirstOrDefault(a => a.Key == State.Action)?.Line ?? MapData.Actions[0].Line;
            text = string.Join("\n", new[] { $"【改动位置】函数 {Str(f, "short")}（{d.Project} 架构地图，不在地图的任何一步里）", $"【动作】{action}",
                $"【要改的】{(string.IsNullOrWhiteSpace(State.Note) ? "（见下面我的说明）" : State.Note.Trim())}" }.Concat(fn));
        }
        text += Tr.ReplyLine();
        CopyOrder(text, steps, Str(f, "short"), Tr.T("drillin-copied-change-order-for", ("str", Str(f, "short"))), new[] { Str(f, "file") });
    }

    /// <summary>Into a function inside a step, as from the changes page: the step, then the function.</summary>
    public void DrillToFunction(string step, string file, string name, int line)
    {
        if (Data?.IsStep(step) != true) return;
        Enter(step);
        DrillInto(new JsonObject { ["kind"] = "function", ["file"] = file, ["name"] = name, ["line"] = line });
    }

    public async Task AddFunctionTodo(JsonElement f)
    {
        var steps = FunctionSteps(f);
        if (steps.Count == 0)
        {
            ShowMessage(Tr.T("drillin-function-isn-t-in"));
            return;
        }
        var note = Tr.T("drillin-function", ("str", Str(f, "short")), ("str2", Str(f, "file")), ("lines", Lines(f)), ("note", State.Note)).Trim();
        if (await AddBaskets([new Basket { Ids = steps, Action = State.Action, Goals = State.Goals.ToList(), Note = note }]))
            ShowMessage(Tr.T("drillin-added-do-list"));
    }

    /// <summary>An interface goes with the places the map knows it is used, so the host can find the functions there.</summary>
    static JsonObject Module(MapData d, string id)
    {
        var uses = new JsonArray();
        foreach (var (step, info) in d.Users.GetValueOrDefault(id) ?? [])
            uses.Add(new JsonObject { ["step"] = step, ["how"] = info.How, ["at"] = info.At });
        return new JsonObject { ["kind"] = "module", ["id"] = id, ["uses"] = uses };
    }

    public void DrillInto(JsonObject target)
    {
        if (Data == null) return;
        // The host keeps at most 64 places; a longer path would no longer match what it shows.
        if (drillPath.Count >= 64)
        {
            ShowMessage(Tr.T("drillin-path-too-long-click"));
            return;
        }
        drillPath.Add(target);
        if (view != "graph") SetView("graph");
        SendDrill();
    }

    /// <summary>Back to a place on the path; 0 is the map itself.</summary>
    public void DrillTo(int depth)
    {
        if (depth >= drillPath.Count) return;
        drillPath.RemoveRange(depth, drillPath.Count - depth);
        SendDrill();
    }

    public void DrillUp() => DrillTo(Math.Max(0, drillPath.Count - 1));

    /// <summary>From inside a step to the step before or after it on the map, at the same depth.</summary>
    public void DrillSibling(string step)
    {
        if (!Drilling) return;
        drillPath[^1] = new JsonObject { ["kind"] = "step", ["id"] = step };
        SendDrill();
    }

    void SendDrill()
    {
        var path = new JsonArray(drillPath.Select(t => (JsonNode)t.DeepClone()).ToArray());
        _ = Ask("drill", new { path });
        ShowDrill();
        if (!Drilling) DispatcherQueue.TryEnqueue(() => App.Guard(() => graph.Focus(FocusState.Programmatic)));
    }

    /// <summary>The layer page or the map, whichever the path says, with the selection bar only on the map.</summary>
    void PlaceDrill()
    {
        var on = Drilling && view == "graph";
        drill.Visibility = on ? Visibility.Visible : Visibility.Collapsed;
        if (view == "graph") graph.Visibility = on ? Visibility.Collapsed : Visibility.Visible;
        SelectionHost.Visibility = on ? Visibility.Collapsed : Visibility.Visible;
    }

    void ShowDrill()
    {
        PlaceDrill();
        UpdateHeader();
        UpdateCommands();
        details.Rebuild();
    }

    void OnDrillState()
    {
        var raw = Host.Raw("drill");
        // The host started over (another start of the same project) while the page is below the map: it gets the path again.
        if (Drilling && raw.ValueKind != JsonValueKind.Object)
        {
            _ = Ask("drill", new { path = new JsonArray(drillPath.Select(t => (JsonNode)t.DeepClone()).ToArray()) });
            return;
        }
        drill.Show(raw);
        if (Drilling && view == "graph")
        {
            UpdateHeader();
            details.Rebuild();
        }
    }

    /// <summary>Another map is open: its path starts on the map.</summary>
    void DrillForMap(string? map)
    {
        if (map == drillMap) return;
        drillMap = map;
        if (!Drilling) return;
        drillPath.Clear();
        ShowDrill();
    }

    /// <summary>Opens a function's file at its line, for a file named relative to the repository.</summary>
    public void OpenCodeAt(string repoFile, int line)
    {
        var d = Data;
        if (d == null) return;
        var repo = d.Doc.Repo ?? Path.GetDirectoryName(Path.GetDirectoryName(d.MapPath)) ?? "";
        var path = Path.GetFullPath(Path.Combine(repo, repoFile.Replace('/', Path.DirectorySeparatorChar)));
        if (!File.Exists(path)) { ShowMessage(Tr.T("drillin-file-can-t-be"), error: true); return; }
        Launch(path, line);
    }
}
