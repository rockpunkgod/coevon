using ArchMap.Ui;
using System.Text.Json;

namespace ArchMap.Model;

internal sealed record BoundaryRun(string Head, string? Previous, string Generator, int Proposals,
    int Passed, int Failed, int Blocked, int Review, int[] Skipped, BoundaryCase[] Cases, bool Cleaned)
{
    public string Summary => Tr.T("boundary-summary", ("passed", Passed), ("failed", Failed),
        ("review", Review), ("blocked", Blocked)) +
        (Skipped.Length == 0 ? "" : " · " + Tr.T("boundary-skip-count", ("count", Skipped.Length)));
    public string Source => Tr.T("boundary-generator-" + Generator) + (Generator == "agent" ? $" · {Proposals}" : "");
}

internal sealed record BoundaryCase(int Target, string Category, JsonElement Input,
    JsonElement Expected, JsonElement Actual, string Basis, string? Evidence, string Status)
{
    public bool Failed => Status == "failed";
    public string Tone => Status switch { "failed" => "danger", "passed" => "success", _ => "warn" };
    static string Outcome(JsonElement obj)
    {
        if (obj.ValueKind != JsonValueKind.Object) return "—";
        if (obj.TryGetProperty("value", out var value)) return value.GetRawText();
        if (obj.TryGetProperty("exception", out var exception)) return exception.GetString() ?? "—";
        if (obj.TryGetProperty("kind", out var kind)) return kind.GetString() ?? "—";
        if (obj.TryGetProperty("error", out var error)) return Tr.T("boundary-error-" + error.GetString());
        return "—";
    }
    public string BasisText => Tr.T("boundary-basis-" + Basis) + (Evidence == null ? "" : $" · {Evidence}");
    public string Details => $"{Tr.T("boundary-input")}  {Input.GetRawText()}\n" +
        $"{Tr.T("boundary-expected")}  {Outcome(Expected)}\n{Tr.T("boundary-actual")}  {Outcome(Actual)}";
    public string Badge
    {
        get
        {
            static string Short(string s) => s.Length <= 9 ? s : "…";
            var args = Input.EnumerateObject().Take(2).ToArray();
            var input = args.Length == 1 ? Short(args[0].Value.GetRawText()) : "(…)";
            return $"{input}  →  {Short(Outcome(Expected))} ≠ {Short(Outcome(Actual))}";
        }
    }
}

internal sealed partial class SignalOverlay
{
    public BoundaryRun? Boundary { get; private set; }
    public Dictionary<int, List<BoundaryCase>> Checks { get; } = [];
    public HashSet<int> Skipped { get; } = [];
    public string? BoundaryFocus { get; private set; }

    public void Attach(BoundaryRun run, SignalNode[] targets)
    {
        Boundary = run;
        Checks.Clear();
        Skipped.Clear();
        BoundaryFocus = null;
        foreach (var i in run.Skipped)
            if ((uint)i < targets.Length) Skipped.Add(targets[i].Id);
        foreach (var test in run.Cases.OrderByDescending(c => c.Failed))
        {
            if ((uint)test.Target >= targets.Length) continue;
            var n = targets[test.Target];
            if (!Checks.TryGetValue(n.Id, out var checks)) Checks[n.Id] = checks = [];
            checks.Add(test);
            if (test.Failed) BoundaryFocus ??= n.Steps.FirstOrDefault();
        }
    }
}
