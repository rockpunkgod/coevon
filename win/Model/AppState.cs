using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace ArchMap.Model;

/// <summary>
/// What this window remembers per map: selection, page, panes and the note being written. The to-do list, dispatch choices,
/// conversations and recent projects belong to archmap-host. A map opened for the first time starts from what an earlier
/// version had saved for it.
/// </summary>
public sealed class AppState
{
    public List<string> Sel { get; set; } = new();
    public string View { get; set; } = "guide";
    public string Action { get; set; } = "optimize";
    public List<string> Goals { get; set; } = new();
    public string Note { get; set; } = "";
    public bool Details { get; set; } = true;
    public double PaneWidth { get; set; } = 400;
    public bool AllEdges { get; set; }
    public bool Overview { get; set; }
    /// <summary>The last command each required test ran with in this project, by test name, so the next task starts from it.</summary>
    public Dictionary<string, SavedTest> Tests { get; set; } = new();

    static readonly JsonSerializerOptions Options = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.SnakeCaseLower,
        PropertyNameCaseInsensitive = true,
        WriteIndented = false,
        Encoder = System.Text.Encodings.Web.JavaScriptEncoder.UnsafeRelaxedJsonEscaping,
    };

    /// <summary>The same key every version uses: sha1(resolved path, lower case)[:16].</summary>
    static string Name(string mapPath)
    {
        var full = Path.GetFullPath(mapPath).ToLowerInvariant();
        return Convert.ToHexString(SHA1.HashData(Encoding.UTF8.GetBytes(full))).ToLowerInvariant()[..16] + ".json";
    }

    static string FileFor(string mapPath) => Path.Combine(Engine.LocalBase, "maps", Name(mapPath));

    public static AppState Load(string mapPath)
    {
        try
        {
            var file = FileFor(mapPath);
            if (!File.Exists(file)) file = Path.Combine(Engine.LegacyBase, "state", Name(mapPath));
            if (!File.Exists(file)) return new();
            var node = JsonNode.Parse(File.ReadAllText(file, Encoding.UTF8)) as JsonObject;
            if (node == null) return new();
            var state = new AppState();
            if (node["sel"] is JsonArray sel) state.Sel = sel.Select(x => x?.ToString() ?? "").Where(x => x.Length > 0).ToList();
            if (node["view"]?.ToString() is { Length: > 0 } v)
                state.View = v switch
                {
                    // The page was renamed when it became the shared to-do list.
                    "changes" => "todo",
                    "guide" or "flow" or "graph" or "modules" or "todo" or "tasks" => v,
                    _ => "graph",
                };
            if (node["action"]?.ToString() is { Length: > 0 } a) state.Action = a;
            if (node["goals"] is JsonArray g) state.Goals = g.Select(x => x?.ToString() ?? "").ToList();
            state.Note = node["note"]?.ToString() ?? "";
            if (node["details"] is JsonValue d && d.TryGetValue<bool>(out var dv)) state.Details = dv;
            if (node["pane_width"] is JsonValue pw && pw.TryGetValue<double>(out var width) && width is >= 340 and <= 640) state.PaneWidth = width;
            if (node["all_edges"] is JsonValue e && e.TryGetValue<bool>(out var ev)) state.AllEdges = ev;
            if (node["overview"] is JsonValue o && o.TryGetValue<bool>(out var ov)) state.Overview = ov;
            if (node["tests"] is JsonObject tests)
                foreach (var (name, value) in tests)
                    if (value is JsonObject c && c["program"]?.ToString() is { Length: > 0 } program)
                        state.Tests[name] = new SavedTest(program,
                            c["args"] is JsonArray args ? args.Select(x => x?.ToString() ?? "").ToList() : [],
                            c["timeout"] is JsonValue tv && tv.TryGetValue<int>(out var seconds) ? seconds : 120);
            return state;
        }
        catch { return new(); }
    }

    public void Save(string mapPath)
    {
        try
        {
            var file = FileFor(mapPath);
            Directory.CreateDirectory(Path.GetDirectoryName(file)!);
            File.WriteAllText(file, JsonSerializer.Serialize(this, Options), new UTF8Encoding(false));
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
    }
}

/// <summary>A required test's command as the person last saved it.</summary>
public sealed record SavedTest(string Program, List<string> Args, int Timeout);
