using System.Text.Json;

namespace ArchMap.Model;

internal sealed record SignalEvent(string Kind, string Key, int Line)
{
    public bool Risk => Kind is "emptyCatch" or "resource" or "earlyExit" or "untested";
}
internal sealed record SignalNode(int Id, string File, string Symbol, int Line, string[] Steps,
    SignalEvent[] Events, int[] Hits, int[] Frames, int Recent, bool Changed, bool Hot, bool Missing)
{
    public string Name => Symbol.Length > 0 ? Symbol : $"{Path.GetFileName(File)} · {Line}";
}
internal sealed record SignalEdge(int From, int To, string Kind, string Label, int Line, int Target);
internal sealed record SignalWarning(string Changed, string Missing, int Together, int Total);
internal sealed record SignalHistory(bool Available, bool Limited, int Sampled, int SkippedBulk, SignalWarning[] Warnings);
internal sealed record SignalTrace(int External, SignalLocation[] Locations);
internal sealed record SignalLocation(string File, int Line, string State);
internal sealed record SignalReport(string Revision, SignalNode[] Nodes, SignalEdge[] Edges, SignalHistory History,
    SignalTrace Trace, int Scanned, bool Limited, int? Commits, string? Head);
internal sealed record ProbeSample(int Target, int Order, JsonElement Input, JsonElement Output, string? Exception)
{
    static string Format(JsonElement value) => value.ValueKind switch
    {
        JsonValueKind.Undefined => "?",
        JsonValueKind.Object when value.TryGetProperty("$type", out var tag) && tag.ToString() == "undefined" => "undefined",
        _ => value.GetRawText()
    };
    public string Display => $"#{Order} {Input} → {Exception ?? Format(Output)}";
    public string Badge
    {
        get
        {
            var args = Input.EnumerateObject().Take(2).ToArray();
            var start = args.Length switch { 0 => "()", 1 => Format(args[0].Value), _ => "(…)" };
            var end = Exception ?? Format(Output);
            return $"{(start.Length <= 10 ? start : "…")} → {(end.Length <= 12 ? end : "…")}";
        }
    }
}
internal sealed record ProbeRun(bool Success, bool Limited, bool Cleaned, ProbeSample[] Samples, int[] Missing);

// A single map revision owns this in-memory layer. Never persist log text or samples.
internal sealed partial class SignalOverlay
{
    public SignalReport Report { get; }
    public Dictionary<int, SignalNode> Nodes { get; }
    public Dictionary<string, SignalNode[]> Steps { get; }
    public List<(string From, string To, string Kind)> Links { get; } = [];
    public Dictionary<int, List<ProbeSample>> Values { get; } = [];
    public HashSet<int> Missed { get; } = [];
    public ProbeRun? Run { get; private set; }
    public SignalOverlay(SignalReport report)
    {
        Report = report;
        Nodes = report.Nodes.ToDictionary(n => n.Id);
        Steps = report.Nodes.SelectMany(n => n.Steps.Select(s => (s, n)))
            .GroupBy(x => x.s).ToDictionary(g => g.Key, g => g.Select(x => x.n).ToArray());
        foreach (var e in report.Edges)
        {
            // Never expand a shared file into a complete graph of unrelated steps.
            if (Nodes[e.From].Steps is [var a] && Nodes[e.To].Steps is [var b] && a != b)
                Links.Add((a, b, e.Kind));
        }
    }
    public void Attach(ProbeRun run, SignalNode[] targets)
    {
        Run = run;
        Values.Clear();
        Missed.Clear();
        foreach (var i in run.Missing)
            if ((uint)i < targets.Length) Missed.Add(targets[i].Id);
        foreach (var sample in run.Samples)
        {
            if ((uint)sample.Target >= targets.Length) continue;
            var id = targets[sample.Target].Id;
            if (!Values.ContainsKey(id)) Values[id] = [];
            Values[id].Add(sample);
        }
    }
}
