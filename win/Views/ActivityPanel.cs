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
        catch (Exception e) when (e is Engine.LoadError or IOException) { shell.ShowMessage($"读不到任务地图：{e.Message}", error: true); }
        finally { loading = null; }
        Refresh();
    }

    public void Refresh()
    {
        if (shell.Host.Get<ActivityState>("activity") is not { } a)
        {
            rows.Show([("closed", "", () => Kit.Hint("这个窗口已经关闭，请重新打开。"))]);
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
                list.Add(("functions", KeyedStack.Version(functions.Count), () => Kit.Column(4, Kit.Wrap(Kit.Strong("未归图的变动函数"), Kit.Pill(functions.Count > 0 ? "warn" : "success", $"{functions.Count} 个")),
                    Kit.Hint(functions.Count == 0 ? "当前没有未归图的变动函数。" : "把每个函数归到一个步骤，或者明确它不属于任何步骤。结果写在任务地图里，随交付合入。"))));
            foreach (var code in functions)
                list.Add(("function:" + code, KeyedStack.Version(a.Steps, writable), () => Function(code, a.Steps ?? [], writable)));
            var diagnostics = a.Diagnostics ?? [];
            if (diagnostics.Count > 0)
                list.Add(("diagnostics", KeyedStack.Version(diagnostics), () => Diagnostics(diagnostics)));
            if (questions.Count + proposals.Count + functions.Count + diagnostics.Count == 0)
                list.Add(("none", "", () => Kit.Hint("没有待答问题、地图提案或需要归类的函数。")));
        }
        rows.Show(list);
    }

    static List<JsonElement> Array(JsonElement e) => e.ValueKind == JsonValueKind.Array ? [.. e.EnumerateArray()] : [];
    static string Id(JsonElement row) => RunOverlay.Text(row, "id");

    Task<bool> Act(object action) => shell.Ask("actOnActivity", new { action });

    UIElement Note(ActivityState a)
    {
        // Which map this is about, in words. Its place on disk is not something to read here.
        var path = Kit.Hint(a.Task ? "这个任务自己的地图" : "当前项目的地图");
        ToolTipService.SetToolTip(path, a.Map);
        var again = Kit.Ghost("", "重新核对", () => _ = Act(new { kind = "refresh" }));
        again.IsEnabled = !a.Busy;
        again.VerticalAlignment = VerticalAlignment.Top;
        var panel = Kit.Column(8, Kit.Split(path, again));
        if (a.Busy) panel.Children.Add(Kit.Row(8, new ProgressRing { IsActive = true, Width = 16, Height = 16 }, Kit.Hint("正在核对当前内容…")));
        if (a.ReadOnly is { } reason) panel.Children.Add(new InfoBar { IsOpen = true, IsClosable = false, Severity = InfoBarSeverity.Informational, Title = "只读", Message = reason });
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
        var panel = Kit.Column(8, Kit.Wrap(Kit.Pill("warn", "等你回答"), Kit.Hint($"{(agent.Length > 0 ? agent : "未知来源")} 问 · {string.Join("、", RunOverlay.Strings(data, "steps"))}")),
            Kit.Selectable(Kit.Strong(RunOverlay.Text(data, "question"))));
        var choices = new RadioButtons { MaxColumns = 1, IsEnabled = writable };
        foreach (var option in options) choices.Items.Add(new RadioButton { Content = new TextBlock { Text = option, TextWrapping = TextWrapping.Wrap } });
        if (choice >= 0 && choice < options.Count) choices.SelectedIndex = choice;
        var own = new TextBox
        {
            Text = typed, AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 56, MaxHeight = 160, IsEnabled = writable,
            PlaceholderText = options.Count > 0 ? "或者自己写回答" : "写回答",
        };
        AutomationProperties.SetName(own, "自己写回答");
        var submit = Kit.Secondary("", "回答，写进地图历史", () => { });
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
                return Kit.Card(Kit.Column(8, Kit.Wrap(Kit.Strong($"地图差异提案 {name}"), Kit.Pill("warn", "待审批")),
                    Kit.Hint(writable ? "正在读取提案所在的地图…" : "现在只能查看，不能审批。")));
            var proposal = row.Deserialize<ActivityEvent>(MapData.JsonOptions)!;
            return Kit.Card(RunPanels.Proposal(() => target, proposal, null, ActualTheme, _ => { },
                (approve, items) => Act(new
                {
                    kind = "review", proposal = name, expected = proposal.Id, approve,
                    items = JsonSerializer.SerializeToElement(items, MapData.JsonOptions),
                })));
        }
        var (tone, text) = kind switch { "approve" => ("success", "已批准"), "reject" => ("danger", "已驳回"), _ => ("neutral", $"状态 {kind}") };
        var panel = Kit.Column(8, Kit.Wrap(Kit.Strong($"地图差异提案 {name}"), Kit.Pill(tone, text)));
        if (kind == "approve")
        {
            if (entry.GetProperty("queued").GetBoolean()) panel.Children.Add(Kit.Hint("已在待办清单里。"));
            else panel.Children.Add(Kit.Secondary("", "重新加入待办", () => shell.Ask("recoverApproval", new { @event = Id(row) })));
        }
        panel.Children.Add(Kit.Disclosure("查看原始数据", () => Kit.Mono(JsonSerializer.Serialize(data, new JsonSerializerOptions(HostClient.Json) { WriteIndented = true }))));
        return Kit.Card(panel);
    }

    UIElement Function(string code, List<NamedStep> steps, bool writable)
    {
        // "Belongs to no step" is a choice like any other. With nothing chosen there is nothing to confirm.
        var choice = new ComboBox
        {
            PlaceholderText = "请选择归属…", HorizontalAlignment = HorizontalAlignment.Stretch, IsEnabled = writable,
            ItemsSource = steps.Select(s => $"{s.Id} {s.Title}").Append("不属于任何步骤").ToList(),
        };
        AutomationProperties.SetName(choice, $"{code} 的归属");
        var save = Kit.Secondary("", "确认归属", () => { });
        AutomationProperties.SetName(save, $"确认 {code} 的归属");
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
        return Kit.Inset(Kit.Column(8, Kit.Mono(code), Kit.Split(choice, save, 8)));
    }

    /// <summary>This panel already sits in a dialog, and Windows allows one at a time, so the check is a flyout.</summary>
    static Task<bool> ConfirmOutside(FrameworkElement at, string code)
    {
        var done = new TaskCompletionSource<bool>();
        var flyout = new Flyout();
        var yes = Kit.Secondary("", "不属于任何步骤", () => { done.TrySetResult(true); flyout.Hide(); });
        flyout.Content = Kit.Column(8, Kit.Strong("确认它不属于任何步骤？"), Kit.Mono(code), Kit.Hint("确认后，地图不再提醒归类这个函数。"), yes);
        flyout.Closed += (_, _) => done.TrySetResult(false);
        flyout.ShowAt(at);
        return done.Task;
    }

    static UIElement Diagnostics(List<ActivityDiagnostic> rows)
    {
        var panel = Kit.Column(8, Kit.Strong("需要留意"));
        foreach (var row in rows)
        {
            panel.Children.Add(Kit.Selectable(Res.Text(row.Text)));
            if (row.Raw is { } raw) panel.Children.Add(Kit.Disclosure("查看原始数据", () => Kit.Mono(raw)));
        }
        return Kit.Card(panel);
    }
}
