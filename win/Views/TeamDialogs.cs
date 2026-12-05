using System.Text.Json;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Views;

/// <summary>
/// Who normally does what in this project. Saving replaces only what this window loaded: if another window saved first, the
/// host refuses and this dialog keeps the choices made here.
/// </summary>
public static class RolesDialog
{
    static readonly string[] Agents = ["codex", "claude", "gemini"], Reviewers = ["manual", "codex", "claude", "gemini"];
    static readonly string[] Efforts = ["", "low", "medium", "high", "xhigh"];

    public static async Task ShowAsync(IShell shell)
    {
        RolesView view;
        try { view = (await shell.Host.CallAsync("roles")).Deserialize<RolesView>(HostClient.Json)!; }
        catch (HostClient.HostError e) { shell.ShowMessage(e.Message, error: true); return; }
        var panel = Kit.Column(12, Res.Text("新的派工会先用这些设置。派工终审时还可以单独修改，已经冻结的任务不受影响。", "SecondaryTextStyle"));
        foreach (var role in view.Roles) panel.Children.Add(Role(role, view.Roles));
        var error = new InfoBar { Severity = InfoBarSeverity.Error, IsOpen = false, IsClosable = false };
        var dialog = new ContentDialog
        {
            Title = "角色与模型", PrimaryButtonText = "保存", CloseButtonText = "取消", DefaultButton = ContentDialogButton.Primary,
            Content = new Border { Width = 500, MaxHeight = 560, Child = Kit.Scroll(Kit.Column(12, error, panel), new Thickness(0, 0, 12, 0)) },
        };
        dialog.PrimaryButtonClick += async (_, e) =>
        {
            var wait = e.GetDeferral();
            try { await shell.Host.CallAsync("saveRoles", new { values = view.Roles.ToDictionary(r => r.Id, r => r.Value), saved = view.Saved }); }
            catch (HostClient.HostError failure)
            {
                e.Cancel = true;
                error.Message = failure.Message;
                error.IsOpen = true;
            }
            finally { wait.Complete(); }
        };
        await shell.ShowDialog(dialog);
    }

    static Border Role(ProjectRole role, List<ProjectRole> all)
    {
        var card = new Border { Style = Res.Style("CardStyle") };
        void Build()
        {
            var v = role.Value;
            var reset = Kit.Ghost("", "恢复默认", () =>
            {
                var d = role.Default;
                (v.Provider, v.Model, v.Effort, v.Reviewer) = (d.Provider, d.Model, d.Effort, d.Reviewer);
                (v.ReviewAgent, v.ReviewModel, v.ReviewEffort) = (d.ReviewAgent, d.ReviewModel, d.ReviewEffort);
                Build();
            }, "恢复成地图里的设置");
            AutomationProperties.SetName(reset, $"{role.Name} 恢复默认");
            var head = Kit.Column(4, Kit.Strong(role.Name), role.Duty is { Length: > 0 } duty ? Kit.Hint(duty) : null);
            var fields = new WrapPanel { HorizontalSpacing = 12, VerticalSpacing = 8 };
            ComboBox Choice(string label, string value, string[] values, Action<string> set, bool rebuild = false)
            {
                var known = values.Contains(value) ? values : [.. values, value];
                var box = new ComboBox
                {
                    Header = label, Width = 140, SelectedIndex = Array.IndexOf(known, value),
                    ItemsSource = known.Select(x => x switch { "" => "模型默认", "manual" => "人工验收", _ => Kit.Provider(x) }).ToList(),
                };
                box.SelectedIndex = Array.IndexOf(known, value);
                AutomationProperties.SetName(box, $"{role.Name} {label}");
                box.SelectionChanged += (_, _) =>
                {
                    if (box.SelectedIndex < 0 || known[box.SelectedIndex] == value) return;
                    set(known[box.SelectedIndex]);
                    if (rebuild) Build();
                };
                return box;
            }
            TextBox Text(string label, string value, Action<string> set)
            {
                var box = new TextBox { Header = label, Width = 200, Text = value };
                AutomationProperties.SetName(box, $"{role.Name} {label}");
                box.TextChanged += (_, _) => set(box.Text.Trim());
                return box;
            }
            // A model name belongs to one client, so changing the client clears it instead of sending a name it cannot run.
            fields.Children.Add(Choice("实施 Agent", v.Provider, Agents, x => { v.Provider = x; v.Model = v.Effort = ""; }, rebuild: true));
            fields.Children.Add(Text("模型", v.Model, x => v.Model = x));
            fields.Children.Add(Choice("推理强度", v.Effort, Efforts, x => v.Effort = x));
            fields.Children.Add(Choice("验收方式", v.ReviewAgent, Reviewers, x => { v.ReviewAgent = x; v.ReviewModel = v.ReviewEffort = ""; }, rebuild: true));
            // Who accepts the work: a role by its name, or the user.
            string[] who = [.. all.Select(r => r.Id), "human"];
            var known = who.Contains(v.Reviewer) ? who : [.. who, v.Reviewer];
            var reviewer = new ComboBox
            {
                Header = "由谁验收", Width = 200, SelectedIndex = Array.IndexOf(known, v.Reviewer),
                ItemsSource = known.Select(id => id == "human" ? "你自己" : all.FirstOrDefault(r => r.Id == id)?.Name ?? id).ToList(),
            };
            AutomationProperties.SetName(reviewer, $"{role.Name} 验收角色");
            reviewer.SelectionChanged += (_, _) => { if (reviewer.SelectedIndex >= 0) v.Reviewer = known[reviewer.SelectedIndex]; };
            fields.Children.Add(reviewer);
            if (v.ReviewAgent != "manual")
            {
                fields.Children.Add(Text("验收模型", v.ReviewModel, x => v.ReviewModel = x));
                fields.Children.Add(Choice("验收强度", v.ReviewEffort, Efforts, x => v.ReviewEffort = x));
            }
            card.Child = Kit.Column(12, Kit.Split(head, reset), fields);
        }
        Build();
        return card;
    }
}

/// <summary>Agents seen in this workspace, including ones started elsewhere. Each card says where its claim comes from.</summary>
public static class AgentsDialog
{
    public static async Task ShowAsync(IShell shell)
    {
        var rows = Kit.Column(8);
        async Task Load()
        {
            rows.Children.Clear();
            List<AgentCard> cards;
            try { cards = (await shell.Host.CallAsync("agents")).Deserialize<List<AgentCard>>(HostClient.Json) ?? []; }
            catch (HostClient.HostError e)
            {
                rows.Children.Add(Kit.Tone("danger", $"活动读取失败：{e.Message}"));
                return;
            }
            rows.Children.Clear();
            rows.Children.Add(Kit.Split(
                Kit.Hint(string.Join("　", new[] { "运行", "等待", "完成", "失败", "未核验" }.Select(s => $"{s} {cards.Count(c => c.State == s)}"))),
                Kit.Ghost("", "刷新", () => _ = Load())));
            if (cards.Count == 0) rows.Children.Add(Kit.Hint("这个工作区还没有 Agent 活动。"));
            foreach (var card in cards) rows.Children.Add(Card(card));
        }
        _ = Load();
        await shell.ShowDialog(new ContentDialog
        {
            Title = "工作区 Agent", CloseButtonText = "关闭",
            Content = new Border { Width = 500, MaxHeight = 560, Child = Kit.Scroll(rows, new Thickness(0, 0, 12, 0)) },
        });
    }

    static Border Card(AgentCard card)
    {
        var tone = card.State switch { "运行" => "accent", "完成" => "success", "失败" => "danger", "等待" => "warn", _ => "neutral" };
        var panel = Kit.Column(8, Kit.Wrap(Kit.Strong(card.Who), Kit.Pill(tone, card.State), card.Role.Length > 0 ? Kit.Role(card.Role) : null),
            Kit.Hint(string.Join(" · ", new[] { card.Task is { Length: > 0 } task ? $"任务「{TaskNames.Of(task)}」" : "", card.Scope, card.Source, card.Time }.Where(x => x.Length > 0))));
        if (card.Activity.Length > 0) panel.Children.Add(Kit.Selectable(Res.Text(card.Activity)));
        if (card.Steps.Count > 0) panel.Children.Add(Kit.Hint("步骤　" + string.Join("、", card.Steps)));
        // A configured or self-reported name is not proof of the model that answered.
        panel.Children.Add(Kit.Hint("实际型号　没法核对"));
        if (card.ReportedModel.Length > 0) panel.Children.Add(Kit.Hint($"Agent 说的型号　{card.ReportedModel}"));
        if (card.ConfiguredModel.Length > 0) panel.Children.Add(Kit.Hint($"配置模型　{card.ConfiguredModel}"));
        return Kit.Card(panel);
    }
}
