using ArchMap.Ui;
using System.Text.Json;

namespace ArchMap.Model;

internal sealed record BoundaryRun(string Head, string? Previous, string Generator, int Proposals,
    int Passed, int Failed, int GuardFailed, int Blocked, int Review, int[] Skipped, BoundaryCase[] Cases, bool Cleaned)
{
    public string Summary => Tr.T("boundary-summary", ("passed", Passed), ("failed", Failed),
        ("review", Review), ("blocked", Blocked)) +
        (Skipped.Length == 0 ? "" : " · " + Tr.T("boundary-skip-count", ("count", Skipped.Length)));
    public string Source => Tr.T("boundary-generator-" + Generator) + (Generator == "agent" ? $" · {Proposals}" : "");
}

internal sealed record BoundaryCase(int Target, string Category, JsonElement Input,
    JsonElement Expected, JsonElement Actual, string Basis, string? Evidence, string Status, string? Issue)
{
    public bool Failed => Status == "failed";
    public string Tone => Status switch { "failed" => "danger", "passed" => "success", _ => "warn" };
    static string Fixed(int type, int whole, int fraction)
    {
        var magnitude = Math.Abs((decimal)whole) + Math.Abs((decimal)fraction) / (type == 2 ? 1000000m : 1000000000m);
        return ((whole < 0 || fraction < 0) ? -magnitude : magnitude).ToString("0.#########", System.Globalization.CultureInfo.InvariantCulture);
    }

    static bool Int(JsonElement obj, string key, out int n)
    {
        n = 0;
        return obj.TryGetProperty(key, out var p) && p.ValueKind == JsonValueKind.Number && p.TryGetInt32(out n);
    }

    static string Outcome(JsonElement obj)
    {
        if (obj.ValueKind != JsonValueKind.Object) return "—";
        if (obj.TryGetProperty("value", out var value))
        {
            if (value.ValueKind == JsonValueKind.Object && value.TryGetProperty("format", out var fmt) &&
                fmt.ValueKind == JsonValueKind.String && Int(value, "val", out int a) && Int(value, "val2", out int b))
            {
                return fmt.GetString() switch
                {
                    "MICRO" => $"{Fixed(2, a, b)} · MICRO({a}, {b})",
                    "NANO" => $"{Fixed(3, a, b)} · NANO({a}, {b})",
                    "FRACTIONAL" => $"{a}/{b}",
                    "LOG2" => $"{a}/2^{b}",
                    _ => value.GetRawText()
                };
            }
            return value.GetRawText();
        }
        if (obj.TryGetProperty("exception", out var exception)) return exception.GetString() ?? "—";
        if (obj.TryGetProperty("kind", out var kind))
            return kind.GetString() == "guarded" ? Tr.T("boundary-guarded") : kind.GetString() ?? "—";
        if (obj.TryGetProperty("error", out var error)) return Tr.T("boundary-error-" + error.GetString());
        return "—";
    }
    public string BasisText => Tr.T("boundary-basis-" + Basis) + (Evidence == null ? "" : $" · {Evidence}");
    string? FixedScale
    {
        get
        {
            if (!Int(Input, "scale_type", out int type) || type is not (2 or 3)) return null;
            if (Int(Input, "scale", out int whole) && Int(Input, "scale2", out int fraction))
                return whole > 0 && fraction < 0 ? null : Fixed(type, whole, fraction);
            if (Int(Input, "val", out int a) && Int(Input, "val2", out int b) &&
                Int(Input, "numerator", out int num) && Int(Input, "denominator", out int den))
                return $"{Fixed(type, a, b)} × {num}/{den}";
            return null;
        }
    }
    public string Details => $"{Tr.T("boundary-input")}  {Input.GetRawText()}\n" +
        (FixedScale is { } scale ? $"IIO  {scale}\n" : "") +
        $"{Tr.T("boundary-expected")}  {Outcome(Expected)}\n{Tr.T("boundary-actual")}  {Outcome(Actual)}";
    public string Badge
    {
        get
        {
            static string Short(string s) => s switch
            {
                "-2147483648" or "-9223372036854775808" => "MIN",
                "2147483647" or "4294967295" or "9223372036854775807" or "18446744073709551615" => "MAX",
                _ => s.Length <= 9 ? s : "…"
            };
            static string Brief(JsonElement obj) => Short(Outcome(obj).Split(" · ", 2)[0]);
            var args = Input.EnumerateObject().Take(3).ToArray();
            var input = FixedScale is { } fixedInput ? Short(fixedInput.Replace(" ", "")) :
                (args.Length > 2 ? "(…)" : string.Join(", ", args.Select(a => Short(a.Value.GetRawText()))));
            if (Issue is "divzero" or "overflow" or "shift" or "nullaccess" or "panic")
                return $"{input}  →  {Tr.T("boundary-" + Issue)}";
            return $"{input}  →  {Brief(Expected)} ≠ {Brief(Actual)}";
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
        foreach (var test in run.Cases.OrderByDescending(c => c.Failed).ThenBy(c => c.Basis == "checked"))
        {
            if ((uint)test.Target >= targets.Length) continue;
            var n = targets[test.Target];
            if (!Checks.TryGetValue(n.Id, out var checks)) Checks[n.Id] = checks = [];
            checks.Add(test);
            if (test.Failed) BoundaryFocus ??= n.Steps.FirstOrDefault();
        }
    }
}
