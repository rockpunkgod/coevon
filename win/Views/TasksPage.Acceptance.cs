using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Views;

public sealed partial class TasksPage
{
    // Use the host's checks against the current snapshot. A delivery note, a list
    // of changed steps or a cached green test badge is not proof of acceptance.
    static bool HasReport(TaskState t) =>
        !t.Legacy && t.Stages is { Count: > 0 } && (t.Changes?.Files.Count > 0 ||
        t.Redlines?.Scope == "violated" || t.Stages.Any(s => s.Delivery != null) || t.Merged);

    static bool OutsideScope(TaskState t) =>
        t.Running == null && !t.Merged && t.Redlines is { State: "ready", Scope: "violated" } checks &&
        checks.Rows?.Any(r => r.Outside is { Count: > 0 }) == true;

    static StackPanel TrialGoal(string goal)
    {
        var text = Kit.Selectable(Res.Text(goal));
        text.MaxLines = 3;
        text.TextTrimming = TextTrimming.CharacterEllipsis;
        ToolTipService.SetToolTip(text, goal);
        return Kit.Column(4, Kit.Hint(Tr.T("guide-original")), text);
    }

    UIElement TrialStart(TaskState t, string goal)
    {
        // Only the frozen plan says what is writable. The map may have changed
        // since then, so never reconstruct permissions from today's labels.
        var files = (t.Stages ?? []).SelectMany(s => s.Files).Distinct().Order().ToList();
        var allowed = Kit.Disclosure(Tr.T("guide-file-count", ("count", files.Count)), () =>
            Kit.Column(8, Kit.Selectable(Kit.Mono(string.Join("\n", files))), Kit.Selectable(Kit.Mono(t.Path + "\n" + t.Base))));
        AutomationProperties.SetAutomationId(allowed, "GuideTrialFiles");
        return Kit.Card(Kit.Column(10, TrialGoal(goal), allowed));
    }

    UIElement TrialReport(TaskState t)
    {
        var map = shell.Data;
        var features = map?.Features;
        var stages = t.Stages ?? [];
        var checks = t.Running == null && t.Redlines is { State: "ready" } ? t.Redlines : null;
        var rows = checks?.Rows ?? [];
        var outside = rows.SelectMany(r => r.Outside ?? []).ToHashSet(StringComparer.Ordinal);
        var heading = Kit.Strong(Tr.T("guide-report"));
        var panel = Kit.Column(10, heading);
        AutomationProperties.SetAutomationId(heading, "GuideReport");
        string Names(IEnumerable<string> names) => string.Join(Tr.T("list-sep"), names.Distinct().Take(4));
        var groups = features?.Groups ?? [];
        if (outside.Count > 0 && !t.Merged)
        {
            string BlockedName(string file)
            {
                var index = groups.FindIndex(g => g.Files.Contains(file) || g.ReadOnlyFile == file);
                return index < 0 ? file : features!.Name(index);
            }
            var blocked = Names(outside.Select(BlockedName));
            panel.Children.Add(new InfoBar { IsOpen = true, IsClosable = false, Severity = InfoBarSeverity.Error,
                Title = Tr.T("guide-stop"), Message = Tr.T("guide-outside", ("names", blocked)) });
        }
        else if (checks?.Scope == "clean") panel.Children.Add(Kit.Tone("success", Tr.T("guide-clean")));
        else panel.Children.Add(Kit.Tone("warn", Tr.T(checks?.Scope == "violated" ? "guide-scope-error" : "guide-unknown")));

        if (t.TrialGoal is { Length: > 0 } goal) panel.Children.Add(TrialGoal(goal));
        var changed = t.Changes?.Files.ToHashSet(StringComparer.Ordinal);
        var matched = Enumerable.Range(0, groups.Count).Where(i => changed != null && groups[i].Files.Any(changed.Contains)).ToList();
        var area = matched.Select(i => groups[i]).ToList();
        var steps = stages.Where(s => changed == null || s.Files.Any(changed.Contains)).SelectMany(s => s.Steps).Distinct().ToList();
        var names = area.Count > 0 ? Names(matched.Select(features!.Name)) : Names(steps.Select(id => map?.Title(id) ?? id));
        if (changed != null)
        {
            panel.Children.Add(changed.Count == 0 ? Kit.Hint(Tr.T("tasks-no-changes-2")) :
                Kit.Strong(names.Length == 0 ? Tr.T("guide-file-change", ("count", changed.Count))
                : Tr.T("guide-changed", ("names", names), ("count", changed.Count))));
        }
        foreach (var note in stages.Select(s => s.Delivery?.Note?.Trim()).Where(n => !string.IsNullOrEmpty(n)).Distinct().Take(3))
        {
            var summary = Kit.Selectable(Kit.Hint(Tr.T("guide-said", ("note", note!))));
            summary.MaxLines = 4;
            summary.TextTrimming = TextTrimming.CharacterEllipsis;
            panel.Children.Add(summary);
        }

        // Coevon's own map check remains in Details. It cannot validate a user journey.
        var tests = rows.Where(r => r.Test != null).ToList();
        var total = stages.Sum(s => s.ProjectTestCount ?? s.RequiredTests.Count);
        var passed = tests.Count(r => r.Result == "passed");
        if (total == 0)
        {
            if (outside.Count == 0) panel.Children.Add(Kit.Hint(Tr.T("guide-no-tests")));
        }
        else if (tests.Any(r => r.Result == "failed"))
            panel.Children.Add(Kit.Tone("danger", Tr.T("guide-failed", ("names", Names(tests.Where(r => r.Result == "failed").Select(r => r.Test!))))));
        else
            panel.Children.Add(Kit.Tone(passed == total && total == tests.Count ? "success" : "warn",
                Tr.T("guide-test-count", ("passed", passed), ("total", total))));
        if (changed is { Count: > 0 } && outside.Count == 0)
        {
            var page = area.Concat(area.SelectMany(g => g.Affected).Distinct().Select(i => groups[i]))
                .Select(g => g.Page).FirstOrDefault(p => p.Length > 0);
            var task = names.Length > 0 ? names : t.Title ?? t.Id;
            panel.Children.Add(Kit.Hint(page == null ? Tr.T("guide-manual", ("names", task))
                : Tr.T("guide-page-check", ("page", page), ("names", task))));
        }
        panel.Children.Add(Details(t));
        return Kit.Card(panel);
    }

    Expander Details(TaskState t)
    {
        var disclosure = Kit.Disclosure(Tr.T("guide-details"), () => TaskEvidence(t));
        AutomationProperties.SetAutomationId(disclosure, "GuideReportDetails");
        return disclosure;
    }

    UIElement TaskEvidence(TaskState t)
    {
        var info = Kit.Column(10, Kit.Selectable(Kit.Mono(t.Path + "\n" + t.Base)), Redlines(t.Redlines));
        if (t.TrialGoal is { Length: > 0 } goal) info.Children.Add(Kit.Selectable(Res.Text(goal)));
        foreach (var s in t.Stages ?? [])
        {
            info.Children.Add(Kit.Strong(s.Role));
            info.Children.Add(Kit.Selectable(Kit.Mono(string.Join("\n", s.Files))));
            if (s.Delivery is { } delivery) info.Children.Add(Kit.Selectable(Kit.Hint(delivery.Note)));
            foreach (var id in s.Steps.Distinct().Where(id => shell.Data?.ById.ContainsKey(id) == true))
                info.Children.Add(Kit.Ghost("\uE721", shell.Data!.Title(id), () => shell.Enter(id)));
        }
        if (t.Running == null)
        {
            var save = Kit.Ghost("\uE74E", Tr.T("guide-raw"), () => ExportDiff(t));
            AutomationProperties.SetAutomationId(save, "GuideRawDiff");
            info.Children.Add(save);
        }
        info.Children.Add(Changes(t, null));
        return info;
    }

    async Task<bool> ExportDiff(TaskState t)
    {
        try
        {
            var result = await shell.Host.CallAsync("exportTaskDiff", new { seen = new { task = t.Id, attempt = t.Attempt } });
            var file = result.GetProperty("file").GetString()!;
            await shell.ShowDialog(new ContentDialog { Title = Tr.T("guide-raw-saved"),
                Content = Kit.Selectable(Kit.Mono(file)), CloseButtonText = Tr.T("library-close") });
            return true;
        }
        catch (HostClient.HostError error)
        {
            shell.ShowMessage(error.Message, error: true);
            return false;
        }
    }
}
