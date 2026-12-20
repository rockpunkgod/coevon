using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using System.Text.Json;

namespace ArchMap.Views;

internal sealed partial class SignalPanel
{
    readonly bool boundaryOnly;
    bool bySelection;
    string? boundaryStep;

    static bool BoundaryEligible(SignalNode n) => Eligible(n) || (n.Symbol.Length > 0 &&
        Path.GetExtension(n.File) is ".c" or ".h" or ".cpp" or ".hpp" or ".cc" or ".cxx" or ".hh" or ".hxx" or ".rs");

    internal static UIElement BoundarySummary(BoundaryRun run)
    {
        var summary = Kit.Tone(run.Failed > 0 ? "danger" : run.Passed == run.Cases.Length && run.Skipped.Length == 0 ? "success" : "warn", run.Summary);
        AutomationProperties.SetAutomationId(summary, "BoundaryOutcome");
        AutomationProperties.SetName(summary, run.Summary);
        var column = Kit.Column(4, summary, Kit.Hint(run.Source + " · " + Tr.T("boundary-cleaned")));
        if (run.GuardFailed > 0)
            column.Children.Add(Kit.Hint(Tr.T("boundary-guard-count", ("count", run.GuardFailed))));
        return column;
    }

    static UIElement CaseView(BoundaryCase test, int? primarySite = null)
    {
        var values = Kit.Mono(test.Details);
        values.IsTextSelectionEnabled = true;
        if (primarySite != null)
        {
            AutomationProperties.SetAutomationId(values, "BoundaryFirst-" + primarySite);
            AutomationProperties.SetName(values, test.Details);
        }
        var category = test.Category == "agent" ? "extra" : test.Category;
        var issue = string.IsNullOrEmpty(test.Issue) || category == test.Issue ? "" : " · " + Tr.T("boundary-" + test.Issue);
        return Kit.Column(3, Kit.Tone(test.Tone, Tr.T("boundary-" + test.Status) + " · " + Tr.T("boundary-" + category) + issue),
            values, Kit.Hint(test.BasisText));
    }

    internal static UIElement BoundaryDetails(SignalOverlay data, SignalNode site)
    {
        if (data.Skipped.Contains(site.Id)) return Kit.Tone("warn", Tr.T("boundary-unsupported"));
        var rows = data.Checks[site.Id];
        var first = rows.FirstOrDefault(t => t.Failed) ?? rows.FirstOrDefault(t => t.Status is "blocked" or "review");
        var box = Kit.Column(6);
        if (first != null)
            box.Children.Add(CaseView(first, site.Id));
        var more = rows.Where(t => !ReferenceEquals(t, first)).ToArray();
        if (more.Length > 0)
            box.Children.Add(Kit.Disclosure(Tr.T("boundary-cases") + $" · {more.Length}", () =>
                Kit.Column(10, more.Select(t => CaseView(t)).ToArray())));
        return box;
    }

    UIElement BoundaryEditor(SignalOverlay data)
    {
        if (string.IsNullOrEmpty(data.Report.Head)) return Kit.Tone("warn", Tr.T("boundary-git"));
        // The graph search also returns neighbours. Don't select them for execution.
        var options = data.Report.Nodes.Where(n => BoundaryEligible(n) && (!bySelection || n.Steps.Any(shell.SelSet.Contains))).ToArray();
        if (options.Length == 0) return Kit.Tone("warn", Tr.T("boundary-unsupported"));
        var choices = new Dictionary<int, CheckBox>();
        var content = Kit.Column(8, Kit.Hint(Tr.T("boundary-help")));
        if (options.Any(n => !Eligible(n))) content.Children.Add(Kit.Hint(Tr.T("boundary-native")));
        if (bySelection)
        {
            var uncovered = shell.Sel.Where(id => !options.Any(n => n.Steps.Contains(id))).ToArray();
            if (uncovered.Length > 0) content.Children.Add(Kit.Tone("warn", Tr.T("boundary-skipped") + " · " + string.Join(", ", uncovered.Take(16))));
        }
        var status = Kit.Tone("warn", "");
        if (data.Report.Limited) content.Children.Add(Kit.Tone("warn", Tr.T("signals-limited")));
        foreach (var n in options)
        {
            var name = $"{string.Join(", ", n.Steps)}  {n.Name} · {n.File} · {n.Line}".Trim();
            var pick = new CheckBox { Content = Kit.Mono(name), IsChecked = options.Length <= 16 &&
                (bySelection || (data.Boundary != null ? data.Checks.ContainsKey(n.Id) : n.Hits.Length > 0)) };
            AutomationProperties.SetAutomationId(pick, $"BoundaryWatch-{n.File}-{n.Line}");
            AutomationProperties.SetName(pick, name);
            choices[n.Id] = pick;
            content.Children.Add(pick);
        }

        var compare = new CheckBox { Content = Kit.Hint(Tr.T("boundary-compare")), IsChecked = true };
        AutomationProperties.SetAutomationId(compare, "BoundaryCompare");
        content.Children.Add(compare);
        var chat = shell.Host.Get<ChatState>("chat");
        var canAsk = chat != null && !string.IsNullOrWhiteSpace(chat.Model) && chat.Provider is "codex" or "claude" or "gemini";
        var agent = new CheckBox { IsChecked = canAsk, IsEnabled = canAsk,
            Content = Kit.Hint(Tr.T("boundary-agent") + (canAsk ? $" · {chat!.ProviderName} {chat.Model}" : "")) };
        AutomationProperties.SetAutomationId(agent, "BoundaryAgent");
        content.Children.Add(agent);
        content.Children.Add(Kit.Hint(Tr.T(canAsk ? "boundary-provider" : "boundary-local")));
        string? python = null, node = null, clang = null, rustc = null;
        content.Children.Add(Kit.Disclosure(Tr.T("boundary-runtime"), () =>
        {
            var paths = Kit.Hint("");
            async Task<bool> Pick()
            {
                if (busy) return false;
                var path = await shell.PickSignalFile(true);
                if (path == null) return true;
                if (string.Equals(Path.GetFileName(path), "python.exe", StringComparison.OrdinalIgnoreCase)) python = path;
                else if (string.Equals(Path.GetFileName(path), "node.exe", StringComparison.OrdinalIgnoreCase)) node = path;
                else if (Path.GetFileName(path).ToLowerInvariant() is "clang.exe" or "clang++.exe") clang = path;
                else if (string.Equals(Path.GetFileName(path), "rustc.exe", StringComparison.OrdinalIgnoreCase)) rustc = path;
                else { paths.Text = Tr.T("boundary-tools"); return false; }
                paths.Text = string.Join("\n", new[] { python, node, clang, rustc }.Where(s => s != null));
                return true;
            }
            return Kit.Column(4, Kit.Hint(Tr.T("boundary-tools")), Kit.Ghost("\uE8E5", Tr.T("changes-open-file"), Pick), paths);
        }));
        content.Children.Add(Kit.Tone("warn", Tr.T("boundary-consent")));
        async Task<bool> Run()
        {
            if (busy) return false;
            var targets = options.Where(n => choices[n.Id].IsChecked == true).ToArray();
            if (targets.Length is < 1 or > 16) { status.Text = Tr.T("boundary-count"); return false; }
            var ask = canAsk && agent.IsChecked == true;
            var request = JsonSerializer.Serialize(new {
                head = data.Report.Head, compare = compare.IsChecked == true, python, node, clang, rustc,
                agent = ask ? new { provider = chat!.Provider, model = chat.Model, effort = string.IsNullOrEmpty(chat.Effort) ? null : chat.Effort } : null,
                targets = targets.Select(n => new { n.File, n.Symbol, n.Line })
            }, HostClient.Json);
            busy = running = true;
            foreach (var pick in choices.Values) pick.IsEnabled = false;
            compare.IsEnabled = agent.IsEnabled = false;
            status.Text = Tr.T("boundary-running");
            try
            {
                var raw = await Engine.RunAsync(map.MapPath, ["--repo", map.Repo, "signal-boundary", "--confirm", "--expected", data.Report.Revision], CancellationToken.None, request);
                var result = JsonSerializer.Deserialize<BoundaryRun>(raw, HostClient.Json);
                if (result?.Cleaned != true || result.Head != data.Report.Head || map != shell.Data)
                { status.Text = Tr.T("guide-stale"); return false; }
                data.Attach(result, targets);
                boundaryStep = data.BoundaryFocus ?? targets.SelectMany(n => n.Steps).FirstOrDefault();
                if (boundaryStep != null)
                {
                    pin = true;
                    running = false;
                    dialog.Hide();
                }
                else Render(data);
                return true;
            }
            catch (Exception ex) when (ex is Engine.LoadError or JsonException or IOException or System.ComponentModel.Win32Exception)
            { status.Text = ex.Message; return false; }
            finally
            {
                foreach (var pick in choices.Values) pick.IsEnabled = true;
                compare.IsEnabled = true;
                agent.IsEnabled = canAsk;
                running = busy = false;
            }
        }
        var run = Kit.Primary("\uE768", Tr.T("boundary-run"), Run);
        AutomationProperties.SetAutomationId(run, "BoundaryRun");
        content.Children.Add(run);
        content.Children.Add(status);
        return content;
    }
}
