using System.Text.Json;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Views;

/// <summary>
/// Open questions, map proposals and changed functions that no step covers yet, for the project or for one task. Every write
/// goes through the host, which checks that the map and files are still the ones shown here.
/// </summary>
public sealed partial class ActivityPanel : UserControl
{
    readonly IShell shell;
    readonly KeyedStack rows = new(12, animate: false);
    // Typed answers and choices outlive each reload that follows a write.
    readonly Dictionary<string, (string Text, int Choice)> answers = [];
    readonly Dictionary<string, int> picks = [];
    MapData? map;
    string? loading;

    public ActivityPanel(IShell shell)
    {
        this.shell = shell;
        Content = rows;
    }

    /// <summary>A proposal is checked against the map it was made on, which for a task is the task's own.</summary>
    async Task LoadMap(ActivityState a)
    {
        if (!a.Task) { map = shell.Data; return; }
        if (map != null && string.Equals(map.MapPath, a.Map, StringComparison.OrdinalIgnoreCase) || loading == a.Map) return;
        loading = a.Map;
        try
        {
            var repo = shell.Host.Get<TaskState>("task")?.Path;
            map = await Task.Run(() => Engine.LoadAsync(a.Map, CancellationToken.None, repo));
        }
        catch (Exception e) when (e is Engine.LoadError or IOException) { shell.ShowMessage(Tr.T("activity-can-t-read-task", ("message", e.Message)), error: true); }
        finally { loading = null; }
        Refresh();
    }

    public void Refresh()
    {
        if (shell.Host.Get<ActivityState>("activity") is not { } a)
        {
            rows.Show(new (string, string, Func<UIElement>)[] { ("closed", "", () => Kit.Hint(Tr.T("activity-window-has-closed-open"))) });
            return;
        }
        var list = new List<(string, string, Func<UIElement>)>
        {
            ("note", KeyedStack.Version(a.Note, a.Busy, a.ReadOnly, a.Functions != null), () => Note(a)),
        };
        // While the host is checking there is nothing safe to act on, so only its progress is shown.
        if (a.Functions is { } functions)
        {
            var writable = a.ReadOnly == null && !a.Busy;
            var questions = Array(a.Questions);
            var proposals = Array(a.Proposals);
            foreach (var q in questions)
                list.Add(("question:" + Id(q), KeyedStack.Version(q, writable), () => Question(q, writable)));
            if (proposals.Count > 0 && map == null) _ = LoadMap(a);
            foreach (var p in proposals)
                list.Add(("proposal:" + Id(p.GetProperty("row")), KeyedStack.Version(p, writable, map != null), () => Proposal(p, writable)));
            if (a.Task)
                list.Add(("functions", KeyedStack.Version(functions.Count), () => Kit.Column(4, Kit.Wrap(Kit.Strong(Tr.T("activity-changed-functions-not-on")), Kit.Pill(functions.Count > 0 ? "warn" : "success", Tr.T("details-text-3", ("count", functions.Count)))),
                    Kit.Hint(functions.Count == 0 ? Tr.T("activity-no-changed-functions-are") : Tr.T("activity-put-each-function-into")))));
            foreach (var code in functions)
                list.Add(("function:" + code, KeyedStack.Version(a.Steps, writable), () => Function(code, a.Steps ?? [], writable)));
            var diagnostics = a.Diagnostics ?? [];
            if (diagnostics.Count > 0)
                list.Add(("diagnostics", KeyedStack.Version(diagnostics), () => Diagnostics(diagnostics)));
            if (questions.Count + proposals.Count + functions.Count + diagnostics.Count == 0)
                list.Add(("none", "", () => Kit.Hint(Tr.T("activity-no-open-questions-map"))));
        }
        rows.Show(list);
    }

    static List<JsonElement> Array(JsonElement e) => e.ValueKind == JsonValueKind.Array ? [.. e.EnumerateArray()] : [];
    static string Id(JsonElement row) => RunOverlay.Text(row, "id");

    Task<bool> Act(object action) => shell.Ask("actOnActivity", new { action });

    UIElement Note(ActivityState a)
    {
        // Which map this is about, in words. Its place on disk is not something to read here.
        var path = Kit.Hint(a.Task ? Tr.T("activity-task-s-own-map") : Tr.T("activity-current-project-s-map"));
        ToolTipService.SetToolTip(path, a.Map);
        var again = Kit.Ghost("", Tr.T("panels-check-again"), () => _ = Act(new { kind = "refresh" }));
        again.IsEnabled = !a.Busy;
        again.VerticalAlignment = VerticalAlignment.Top;
        var panel = Kit.Column(8, Kit.Split(path, again));
        if (a.Busy) panel.Children.Add(Kit.Row(8, new ProgressRing { IsActive = true, Width = 16, Height = 16 }, Kit.Hint(Tr.T("activity-checking-current-content"))));
        if (a.ReadOnly is { } reason) panel.Children.Add(new InfoBar { IsOpen = true, IsClosable = false, Severity = InfoBarSeverity.Informational, Title = Tr.T("activity-read-only"), Message = reason });
        if (a.Note.Length > 0)
        {
            var failed = a.Functions == null && !a.Busy;
            var bar = new InfoBar { IsOpen = true, IsClosable = false, Severity = failed ? InfoBarSeverity.Error : InfoBarSeverity.Success, Message = a.Note };
            AutomationProperties.SetLiveSetting(bar, AutomationLiveSetting.Polite);
            panel.Children.Add(bar);
        }
        return panel;
    }

    UIElement Question(JsonElement q, bool writable)
    {
        var id = Id(q);
        var data = q.TryGetProperty("data", out var d) ? d : default;
        var options = RunOverlay.Strings(data, "options");
        var (typed, choice) = answers.GetValueOrDefault(id, ("", -1));
        var agent = RunOverlay.Text(q, "agent");
        var panel = Kit.Column(8, Kit.Wrap(Kit.Pill("warn", Tr.T("activity-waiting-for-your-answer")), Kit.Hint(Tr.T("activity-asked", ("agent", (agent.Length > 0 ? agent : Tr.T("activity-unknown-source"))), ("join", string.Join(Tr.T("list-sep"), RunOverlay.Strings(data, "steps")))))),
            Kit.Selectable(Kit.Strong(RunOverlay.Text(data, "question"))));
        var choices = new RadioButtons { MaxColumns = 1, IsEnabled = writable };
        foreach (var option in options) choices.Items.Add(new RadioButton { Content = new TextBlock { Text = option, TextWrapping = TextWrapping.Wrap } });
        if (choice >= 0 && choice < options.Count) choices.SelectedIndex = choice;
        var own = new TextBox
        {
            Text = typed, AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 56, MaxHeight = 160, IsEnabled = writable,
            PlaceholderText = options.Count > 0 ? Tr.T("panels-or-write-your-own") : Tr.T("panels-write-answer"),
        };
        AutomationProperties.SetName(own, Tr.T("activity-write-your-own-answer"));
        var submit = Kit.Secondary("", Tr.T("panels-answer-write-into-map"), () => { });
        string Answer() => own.Text.Trim().Length > 0 ? own.Text.Trim() : choices.SelectedIndex >= 0 && choices.SelectedIndex < options.Count ? options[choices.SelectedIndex] : "";
        void Changed()
        {
            answers[id] = (own.Text, choices.SelectedIndex);
            submit.IsEnabled = writable && Answer().Length > 0;
        }
        // Only one of the two can be the answer, so using one clears the other.
        own.TextChanged += (_, _) => { if (own.Text.Trim().Length > 0 && choices.SelectedIndex >= 0) choices.SelectedIndex = -1; Changed(); };
        choices.SelectionChanged += (_, _) => { if (choices.SelectedIndex >= 0 && own.Text.Trim().Length > 0) own.Text = ""; Changed(); };
        submit.Click += (_, _) => _ = Act(new { kind = "answer", id, text = Answer() });
        Changed();
        if (options.Count > 0) panel.Children.Add(choices);
        return Kit.Card(Kit.Fill(panel, own, submit));
    }

    UIElement Proposal(JsonElement entry, bool writable)
    {
        var row = entry.GetProperty("row");
        var kind = RunOverlay.Text(row, "kind");
        var data = row.TryGetProperty("data", out var d) ? d : default;
        var name = RunOverlay.Text(data, "proposal");
        if (kind == "proposal")
        {
            if (!writable || map is not { } target)
                return Kit.Card(Kit.Column(8, Kit.Wrap(Kit.Strong(Tr.T("panels-map-difference-proposal", ("name", name))), Kit.Pill("warn", Tr.T("activity-waiting-for-approval"))),
                    Kit.Hint(writable ? Tr.T("activity-reading-map-proposal") : Tr.T("activity-for-now-can-only"))));
            var proposal = row.Deserialize<ActivityEvent>(MapData.JsonOptions)!;
            return Kit.Card(RunPanels.Proposal(() => target, proposal, null, ActualTheme, _ => { },
                (approve, items) => Act(new
                {
                    kind = "review", proposal = name, expected = proposal.Id, approve,
                    items = JsonSerializer.SerializeToElement(items, MapData.JsonOptions),
                })));
        }
        var (tone, text) = kind switch { "approve" => ("success", Tr.T("activity-approved")), "reject" => ("danger", Tr.T("activity-rejected")), _ => ("neutral", Tr.T("activity-state", ("kind", kind))) };
        var panel = Kit.Column(8, Kit.Wrap(Kit.Strong(Tr.T("panels-map-difference-proposal", ("name", name))), Kit.Pill(tone, text)));
        if (kind == "approve")
        {
            if (entry.GetProperty("queued").GetBoolean()) panel.Children.Add(Kit.Hint(Tr.T("activity-s-in-do-list")));
            else panel.Children.Add(Kit.Secondary("", Tr.T("activity-add-do-list-again"), () => shell.Ask("recoverApproval", new { @event = Id(row) })));
        }
        panel.Children.Add(Kit.Disclosure(Tr.T("todo-raw"), () => Kit.Code(JsonSerializer.Serialize(data, new JsonSerializerOptions(HostClient.Json) { WriteIndented = true }))));
        return Kit.Card(panel);
    }

    UIElement Function(string code, List<NamedStep> steps, bool writable)
    {
        // "Belongs to no step" is a choice like any other. With nothing chosen there is nothing to confirm.
        var choice = new ComboBox
        {
            PlaceholderText = Tr.T("activity-choose-where-belongs"), HorizontalAlignment = HorizontalAlignment.Stretch, IsEnabled = writable,
            ItemsSource = steps.Select(s => $"{s.Id} {s.Title}").Append(Tr.T("activity-belongs-no-step")).ToList(),
        };
        AutomationProperties.SetName(choice, Tr.T("activity-where-belongs", ("code", code)));
        var save = Kit.Secondary("", Tr.T("activity-confirm"), () => { });
        AutomationProperties.SetName(save, Tr.T("activity-confirm-where-belongs", ("code", code)));
        void Changed()
        {
            picks[code] = choice.SelectedIndex;
            save.IsEnabled = writable && choice.SelectedIndex >= 0;
        }
        choice.SelectionChanged += (_, _) => Changed();
        choice.SelectedIndex = picks.GetValueOrDefault(code, -1);
        save.Click += async (_, _) =>
        {
            var index = choice.SelectedIndex;
            if (index < 0) return;
            var step = index < steps.Count ? steps[index].Id : null;
            if (step == null && !await ConfirmOutside(save, code)) return;
            if (await Act(new { kind = "classify", code, step })) picks.Remove(code);
        };
        Changed();
        return Kit.Inset(Kit.Column(8, Kit.Code(code), Kit.Split(choice, save, 8)));
    }

    /// <summary>This panel already sits in a dialog, and Windows allows one at a time, so the check is a flyout.</summary>
    static Task<bool> ConfirmOutside(FrameworkElement at, string code)
    {
        var done = new TaskCompletionSource<bool>();
        var flyout = new Flyout();
        var yes = Kit.Secondary("", Tr.T("activity-belongs-no-step"), () => { done.TrySetResult(true); flyout.Hide(); });
        flyout.Content = Kit.Column(8, Kit.Strong(Tr.T("activity-confirm-belongs-no-step")), Kit.Code(code), Kit.Hint(Tr.T("activity-once-confirmed-map-stops")), yes);
        flyout.Closed += (_, _) => done.TrySetResult(false);
        flyout.ShowAt(at);
        return done.Task;
    }

    static UIElement Diagnostics(List<ActivityDiagnostic> rows)
    {
        var panel = Kit.Column(8, Kit.Strong(Tr.T("activity-worth-look")));
        foreach (var row in rows)
        {
            panel.Children.Add(Kit.Selectable(Res.Text(row.Text)));
            if (row.Raw is { } raw) panel.Children.Add(Kit.Disclosure(Tr.T("todo-raw"), () => Kit.Code(raw)));
        }
        return Kit.Card(panel);
    }
}
