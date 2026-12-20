using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using System.Text;
using System.Text.Json;

namespace ArchMap.Views;

internal sealed partial class SignalPanel
{
    readonly IShell shell;
    readonly MapData map;
    readonly CancellationTokenSource cancel = new();
    readonly ContentDialog dialog = new() { Title = Tr.T("signals-title"), CloseButtonText = Tr.T("library-close") };
    readonly StackPanel body = Kit.Column(10);
    readonly TextBox input = new() { AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, Height = 76,
        IsSpellCheckEnabled = false, IsTextPredictionEnabled = false, PlaceholderText = Tr.T("signals-input") };
    readonly TextBox commits = new() { Width = 105, MaxLength = 3, PlaceholderText = Tr.T("signals-week") };
    readonly Dictionary<int, CheckBox> selected = [];
    readonly ScrollViewer scroll;
    SignalOverlay? layer;
    (string File, int Line)? jump;
    bool pin, busy, running, cleared;

    SignalPanel(IShell shell, MapData map, bool boundaries)
    {
        this.shell = shell;
        this.map = map;
        boundaryOnly = boundaries;
        if (boundaryOnly) dialog.Title = Tr.T("boundary-title") + $" · {shell.Sel.Count}";
        layer = map.Signals;
        commits.Text = layer?.Report.Commits?.ToString() ?? "";
        scroll = Kit.Scroll(body, new Thickness(0, 0, 8, 0));
        AutomationProperties.SetAutomationId(input, "SignalsInput");
        AutomationProperties.SetName(input, input.PlaceholderText);
        AutomationProperties.SetName(commits, Tr.T("signals-window"));
        ToolTipService.SetToolTip(commits, Tr.T("signals-window"));
        var find = Kit.Primary("\uE721", Tr.T("signals-find"), () => Find(false));
        AutomationProperties.SetAutomationId(find, "SignalsFind");
        var focus = Kit.Ghost("\uE8B3", Tr.T("signals-focus") + $" · {shell.Sel.Count}", () => Find(true));
        focus.IsEnabled = shell.Sel.Count > 0;
        var clear = Kit.Ghost("\uE75C", Tr.T("signals-clear"), () =>
        {
            if (busy) return;
            layer = map.Signals = null;
            cleared = true;
            input.Text = "";
            dialog.Hide();
        });
        input.GotFocus += (_, _) => input.Height = 76;
        var header = Kit.Column(6, input, Kit.Wrap(find, commits, focus, clear), Kit.Hint(Tr.T("signals-help")));
        var panel = new Grid { RowSpacing = 10, MinWidth = 330 };
        panel.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        panel.RowDefinitions.Add(new RowDefinition());
        Grid.SetRow(scroll, 1);
        if (!boundaryOnly) panel.Children.Add(header);
        panel.Children.Add(scroll);
        dialog.Content = panel;
        dialog.Closing += (_, args) => args.Cancel = running;
        if (layer != null && !boundaryOnly) Render(layer);
    }

    public static async Task Show(IShell shell, MapData map, string? initial = null, bool boundaries = false)
    {
        var panel = new SignalPanel(shell, map, boundaries);
        using var cleanup = panel.cancel;
        if (boundaries) panel.dialog.Opened += async (_, _) => await panel.Find(true);
        else if (initial != null)
        {
            panel.input.Text = initial;
            panel.dialog.Opened += async (_, _) => await panel.Find(false);
        }
        await shell.ShowDialog(panel.dialog);
        cleanup.Cancel();
        if (map != shell.Data) return;
        if (panel.cleared) shell.Select(shell.Sel.ToArray(), shell.FocusId, true);
        else if (panel.jump is { } at) shell.OpenCodeAt(at.File, at.Line);
        else if (panel.pin && panel.layer is { } layer)
        {
            map.Signals = layer;
            if (panel.boundaryStep is { } outcome)
            {
                shell.Select(new[] { outcome });
                shell.Reveal(outcome, "graph");
                shell.ShowDetails();
            }
            else if (layer.Steps.Keys.FirstOrDefault() is { } id)
            {
                if (shell.Sel.Count <= 1) shell.Select(new[] { id });
                else shell.Select(shell.Sel.ToArray(), shell.FocusId, true);
                shell.Reveal(id, "graph");
            }
            else shell.GoTo("graph");
        }
    }

    void Message(string message)
    {
        body.Children.Clear();
        body.Children.Add(Kit.Tone("warn", message));
    }

    async Task<bool> Find(bool focus)
    {
        if (busy) return false;
        var text = focus ? "" : input.Text;
        if (Encoding.UTF8.GetByteCount(text) > 256 * 1024) { Message(Tr.T("guide-trace-long")); return false; }
        var args = new List<string> { "--repo", map.Repo, "signals" };
        if (commits.Text.Trim() is { Length: > 0 } window)
        {
            if (!int.TryParse(window, out int n) || n is < 1 or > 500) { Message(Tr.T("signals-window")); return false; }
            args.Add("--commits");
            args.Add(n.ToString());
        }
        if (focus) foreach (var id in shell.Sel) args.Add("--step=" + id);
        busy = input.IsReadOnly = true;
        body.Children.Clear();
        body.Children.Add(new ProgressRing { IsActive = true });
        try
        {
            var raw = await Engine.RunAsync(map.MapPath, args, cancel.Token, text);
            if (cancel.IsCancellationRequested) return false;
            var report = JsonSerializer.Deserialize<SignalReport>(raw, HostClient.Json);
            if (map != shell.Data || report?.Revision != map.Doc.Revision) { Message(Tr.T("guide-stale")); return false; }
            input.Text = "";
            selected.Clear();
            bySelection = focus;
            layer = new SignalOverlay(report);
            Render(layer);
            return true;
        }
        catch (OperationCanceledException) { return false; }
        catch (Exception ex) when (ex is Engine.LoadError or JsonException or IOException or System.ComponentModel.Win32Exception)
        {
            if (!cancel.IsCancellationRequested) Message(ex.Message);
            return false;
        }
        finally { busy = input.IsReadOnly = false; }
    }

    Button Link(string file, int line, string label)
    {
        var button = Kit.Ghost(null, label, () => { if (!busy) { jump = (file, line); dialog.Hide(); } });
        button.HorizontalContentAlignment = HorizontalAlignment.Left;
        button.HorizontalAlignment = HorizontalAlignment.Stretch;
        button.Content = Kit.Mono(label);
        ToolTipService.SetToolTip(button, $"{file} · {line}");
        return button;
    }

    void Render(SignalOverlay data)
    {
        input.Height = 42;
        body.Children.Clear();
        scroll.ChangeView(null, 0, null, true);
        var r = data.Report;
        if (boundaryOnly)
        {
            body.Children.Add(BoundaryEditor(data));
            return;
        }
        var h = r.History;
        var apply = Kit.Primary("\uE718", Tr.T("signals-pin") + $" · {data.Steps.Count}", () => { if (!busy) { pin = true; dialog.Hide(); } });
        apply.IsEnabled = data.Steps.Count > 0;
        AutomationProperties.SetAutomationId(apply, "SignalsPin");
        body.Children.Add(Kit.Wrap(apply, Kit.Hint(Tr.T("signals-count", ("files", r.Scanned), ("nodes", r.Nodes.Length), ("noise", r.Trace.External)))));
        body.Children.Add(Kit.Hint(Tr.T("signals-legend")));
        if (!h.Available) body.Children.Add(Kit.Hint(Tr.T("signals-nogit")));
        else body.Children.Add(Kit.Hint(Tr.T("signals-history", ("count", h.Sampled), ("bulk", h.SkippedBulk))));
        if (r.Limited || h.Limited) body.Children.Add(Kit.Tone("warn", Tr.T("signals-limited")));
        foreach (var at in r.Trace.Locations.Where(x => x.State != "found"))
            body.Children.Add(Kit.Hint($"{at.File} · {at.Line}   " + Tr.T(at.State == "outOfRange" ? "guide-trace-range" : "guide-trace-unavailable")));
        if (h.Warnings.Length > 0)
        {
            var warning = Kit.Disclosure(Tr.T("signals-missing") + $" · {h.Warnings.Length}", () =>
            {
                var warn = Kit.Column(4);
                foreach (var w in h.Warnings)
                    warn.Children.Add(Link(w.Missing, 1, $"{w.Changed} → {w.Missing}   {w.Together}/{w.Total} ({100 * w.Together / w.Total}%)"));
                return warn;
            });
            warning.Header = Kit.Tone("warn", Tr.T("signals-missing") + $" · {h.Warnings.Length}");
            body.Children.Add(warning);
        }
        if (r.Nodes.Length == 0) { body.Children.Add(Kit.Hint(Tr.T("signals-empty"))); return; }
        if (data.Boundary is { } boundary) body.Children.Add(BoundarySummary(boundary));
        if (data.Run is { } run)
        {
            var outcome = Kit.Tone(run.Success ? "success" : "warn", Tr.T(run.Success ? "signals-success" : "signals-failed") + $" · {run.Samples.Length}");
            AutomationProperties.SetAutomationId(outcome, "SignalsOutcome");
            body.Children.Add(outcome);
            if (run.Limited) body.Children.Add(Kit.Tone("warn", Tr.T("signals-limited")));
            if (data.Missed.Count > 0) body.Children.Add(Kit.Tone("warn", Tr.T("signals-missed") + " · " +
                string.Join(", ", data.Missed.Select(i => data.Nodes[i].Name))));
        }
        if (r.Nodes.Any(BoundaryEligible))
        {
            var tests = Kit.Disclosure(Tr.T("boundary-title"), () => BoundaryEditor(data));
            AutomationProperties.SetAutomationId(tests, "SignalsBoundary");
            body.Children.Add(tests);
        }
        if (r.Nodes.Any(Eligible))
        {
            var probe = Kit.Disclosure(Tr.T("signals-probe"), () => Probe(data));
            AutomationProperties.SetAutomationId(probe, "SignalsProbe");
            body.Children.Add(probe);
        }
        var states = r.Nodes.SelectMany(n => n.Events.Where(e => e.Kind is "read" or "write").Select(e => (n, e)))
            .GroupBy(x => x.e.Key).OrderByDescending(g => g.Count()).ToArray();
        if (states.Length > 0)
            body.Children.Add(Kit.Disclosure(Tr.T("signals-state") + $" · {states.Length}", () =>
            {
                var list = Kit.Column(4);
                foreach (var g in states)
                    list.Children.Add(Kit.Disclosure(g.Key + $" · {g.Count()}", () =>
                    {
                        var readers = Kit.Column(4);
                        readers.Children.Add(Kit.Ghost("\uE721", Tr.T("signals-find") + " · " + g.Key, async () =>
                        {
                            if (busy) return false;
                            input.Text = g.Key;
                            return await Find(false);
                        }));
                        foreach (var (n, e) in g.OrderByDescending(x => x.e.Kind))
                            readers.Children.Add(Link(n.File, e.Line, $"{Kind(e.Kind)} · {n.Name}   {n.File} · {e.Line}"));
                        return readers;
                    }));
                return list;
            }));
        var outgoing = r.Edges.ToLookup(e => e.From);
        int cursor = 0;
        void More()
        {
            int end = Math.Min(cursor + 12, r.Nodes.Length);
            while (cursor < end)
            {
                var n = r.Nodes[cursor++];
                var row = Kit.Column(3);
                var title = n.Name + (n.Steps.Length == 0 ? "" : "  ·  " + string.Join(", ", n.Steps));
                if (n.Frames.Length > 0) title = "#" + string.Join(", ", n.Frames) + "  " + title;
                row.Children.Add(Kit.Tone(n.Frames.Length > 0 ? "danger" : n.Missing ? "warn" : "neutral", title));
                var line = n.Hits.FirstOrDefault(n.Line);
                row.Children.Add(Link(n.File, line, $"{n.File} · {line}"));
                if (data.Checks.ContainsKey(n.Id) || data.Skipped.Contains(n.Id))
                    row.Children.Add(BoundaryDetails(data, n));
                if (n.Recent > 0 || n.Changed) row.Children.Add(Kit.Tone(n.Hot ? "success" : "neutral", Tr.T("signals-recent") + $" · {n.Recent}" + (n.Changed ? "  Δ" : "")));
                if (data.Values.TryGetValue(n.Id, out var values))
                    foreach (var sample in values) row.Children.Add(Kit.Mono(sample.Display));
                foreach (var e in n.Events)
                {
                    if (e.Risk) row.Children.Add(Kit.Tone("warn", Kind(e.Kind)));
                    row.Children.Add(Link(n.File, e.Line, $"{(e.Risk ? "" : Kind(e.Kind))} {e.Key} · {e.Line}"));
                }
                foreach (var e in outgoing[n.Id])
                {
                    var to = data.Nodes[e.To];
                    var arrow = e.Kind == "env" ? "┄" : e.Kind is "call" or "frame" ? "→" : "┄→";
                    row.Children.Add(Link(to.File, e.Target, $"{e.Line} {arrow} {to.Name} · {Kind(e.Kind)} {e.Label}"));
                }
                body.Children.Add(Kit.Card(row));
            }
            if (cursor == r.Nodes.Length) return;
            var next = Kit.Ghost("\uE70D", Tr.T("guide-more", ("count", r.Nodes.Length - cursor)), () => { });
            next.Click += (_, _) => { body.Children.Remove(next); More(); };
            body.Children.Add(next);
        }
        More();
    }

    static bool Eligible(SignalNode n) => n.Symbol.Length > 0 &&
        Path.GetExtension(n.File) is ".py" or ".js" or ".cjs" or ".mjs" or ".ts" or ".cts" or ".mts";
    internal static string Kind(string kind) => kind switch
    {
        "call" => Tr.T("graph-call"),
        "http" => "HTTP",
        "state" => Tr.T("signals-shared"),
        "read" or "write" or "emptyCatch" or "resource" or "earlyExit" or "untested" or "candidate" or "frame"
            or "emit" or "on" or "publish" or "subscribe" or "api" or "request" or "page"
            or "event" or "topic" or "env" or "message" => Tr.T("signals-" + kind.ToLowerInvariant()),
        _ => kind
    };

    UIElement Probe(SignalOverlay data)
    {
        var choices = Kit.Column(3, Kit.Strong(Tr.T("signals-watch")));
        foreach (var n in data.Report.Nodes.Where(Eligible))
        {
            var pick = new CheckBox { Content = Kit.Mono($"{n.Name} · {n.File} · {n.Line}"),
                IsChecked = selected.GetValueOrDefault(n.Id)?.IsChecked ?? data.Values.ContainsKey(n.Id) };
            AutomationProperties.SetAutomationId(pick, $"SignalsWatch-{n.File}-{n.Line}");
            selected[n.Id] = pick;
            choices.Children.Add(pick);
        }
        var program = new TextBox { Header = Tr.T("signals-program"), PlaceholderText = @"C:\…\python.exe" };
        var entry = new TextBox { Header = Tr.T("signals-entry"), PlaceholderText = "tests/reproduce.py" };
        AutomationProperties.SetAutomationId(program, "SignalsProgram");
        AutomationProperties.SetAutomationId(entry, "SignalsEntry");
        var note = Kit.Tone("warn", Tr.T("signals-consent"));
        var status = Kit.Hint("");
        Grid PathField(TextBox field, bool runtime)
        {
            var pick = Kit.IconButton("\uE8E5", Tr.T("changes-open-file") + " · " + field.Header, async () =>
            {
                if (busy) return;
                try
                {
                    if (await shell.PickSignalFile(runtime) is not { } file || busy || cancel.IsCancellationRequested) return;
                    var path = runtime ? file : Path.GetRelativePath(map.Repo, file).Replace('\\', '/');
                    if (!runtime && (Path.IsPathRooted(path) || path.StartsWith("../", StringComparison.Ordinal)))
                    {
                        status.Text = Tr.T("signals-entry");
                        return;
                    }
                    status.Text = "";
                    field.Text = path;
                }
                catch (Exception ex) { status.Text = ex.Message; }
            });
            pick.VerticalAlignment = VerticalAlignment.Bottom;
            return Kit.Split(field, pick, 4);
        }
        async Task<bool> Run()
        {
            if (busy) return false;
            var targets = data.Report.Nodes.Where(n => selected.GetValueOrDefault(n.Id)?.IsChecked == true).ToArray();
            if (targets.Length is < 1 or > 16 || entry.Text.Trim().Length == 0 || program.Text.Trim().Length == 0)
            { status.Text = Tr.T("signals-required"); return false; }
            var request = JsonSerializer.Serialize(new { program = program.Text.Trim(), entry = entry.Text.Trim().Replace('\\', '/'),
                targets = targets.Select(n => new { n.File, n.Symbol, n.Line }) }, HostClient.Json);
            busy = running = true;
            try
            {
                // The host removes the checkout in its finally path. Do not kill it on dialog close.
                var raw = await Engine.RunAsync(map.MapPath, ["--repo", map.Repo, "signal-probe", "--confirm", "--expected", data.Report.Revision], CancellationToken.None, request);
                var run = JsonSerializer.Deserialize<ProbeRun>(raw, HostClient.Json);
                if (run?.Cleaned != true || map != shell.Data) { status.Text = Tr.T("guide-stale"); return false; }
                data.Attach(run, targets);
                Render(data);
                return true;
            }
            catch (Exception ex) when (ex is Engine.LoadError or JsonException or IOException or System.ComponentModel.Win32Exception)
            { status.Text = ex.Message; return false; }
            finally { running = busy = false; }
        }
        var confirm = Kit.Primary("\uE768", Tr.T("signals-run"), Run);
        AutomationProperties.SetAutomationId(confirm, "SignalsRun");
        return Kit.Column(6, choices, PathField(program, true), PathField(entry, false), note, confirm, status);
    }
}
