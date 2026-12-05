using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Views;

/// <summary>
/// The last look before anything is created: who does what, in which files, with which model, what is sent, and what still
/// blocks it. Confirming quotes the revision on screen, so a change made meanwhile is never frozen unseen.
/// </summary>
public sealed partial class ReviewView : UserControl
{
    static readonly string[] Agents = ["codex", "claude", "gemini"], Reviewers = ["manual", "codex", "claude", "gemini"];
    static readonly string[] Efforts = ["", "low", "medium", "high", "xhigh"];

    readonly IShell shell;
    readonly TextBlock sub = Kit.Hint("", wrap: false);
    readonly Border action = new();
    // Role cards side by side end on one line.
    readonly KeyedStack content = new(12), roles = new(12) { Columns = 2, EvenRows = true };
    readonly Dictionary<string, TagStrip> strips = [];
    string actionKey = "";

    public ReviewView(IShell shell)
    {
        this.shell = shell;
        var back = Kit.IconButton("\uE72B", "返回待办", () => _ = shell.Ask("closeReview"));
        var title = Kit.Column(0, Res.Text("派工终审单", "AppSubtitleTextBlockStyle"), sub);
        var left = new Grid { ColumnSpacing = 8 };
        left.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        left.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        Grid.SetColumn(title, 1);
        back.VerticalAlignment = VerticalAlignment.Center;
        Kit.Fill(left, back, title);
        action.VerticalAlignment = VerticalAlignment.Center;
        var head = Kit.Split(left, action);
        head.Padding = new Thickness(16, 12, 16, 8);
        var grid = new Grid();
        grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
        // What is sent out and who does it are two sections of the form, 24 apart.
        var all = Kit.Column(24, content, roles);
        all.MaxWidth = 1680;
        all.HorizontalAlignment = HorizontalAlignment.Left;
        all.Margin = new Thickness(24, 8, 24, 24);
        var scroll = Kit.Scroll(all);
        Grid.SetRow(scroll, 1);
        Kit.Fill(grid, head, scroll);
        Content = grid;
    }

    /// <summary>Alt+1…6 works on the role that has focus, or on the first one.</summary>
    public bool ToggleTag(int index)
    {
        var strip = strips.Values.FirstOrDefault(s => s.FocusState != FocusState.Unfocused || Contains(s)) ?? strips.Values.FirstOrDefault();
        return strip?.Toggle(index) == true;
    }

    bool Contains(DependencyObject parent)
    {
        for (var at = Microsoft.UI.Xaml.Input.FocusManager.GetFocusedElement(XamlRoot) as DependencyObject; at != null;
             at = Microsoft.UI.Xaml.Media.VisualTreeHelper.GetParent(at))
            if (at == parent) return true;
        return false;
    }

    /// <summary>Returns whether a review is open.</summary>
    public bool Refresh()
    {
        if (shell.Host.Get<ReviewState>("review") is not { } r)
        {
            content.Clear();
            roles.Clear();
            strips.Clear();
            // A form opened again starts afresh: its revision is checked by itself again, and nothing still waiting goes out.
            autoChecked = null;
            checkSeq++;
            checking = false;
            actionKey = "";
            return false;
        }
        sub.Text = $"{r.Entries.Count} 条待办 · {r.Roles.Count} 个角色 · 分支 {r.Branch}";
        ShowAction(r);
        AutoCheck(r);
        foreach (var gone in strips.Keys.Where(id => r.Roles.All(role => role.Id != id)).ToList()) strips.Remove(gone);
        content.Show(
        [
            ("state", KeyedStack.Version(r.Ready, r.Busy, r.Passed, r.Problems, r.Results), () => Status(r)),
            ("entries", KeyedStack.Version(r.Entries), () => Entries(r)),
            // Built once and kept, so typing in one box and moving to the other is never interrupted by a rebuild.
            ("limits", "", () => LimitsCard(r)),
        ]);
        // A card is rebuilt when the models its agents are known to have change too, so a list that arrives late is offered.
        roles.Show(r.Roles.Select(role => (role.Id, KeyedStack.Version(role.Id, role.Name, role.Setting, role.Limits, role.Steps,
                r.Models?.GetValueOrDefault(role.Setting.Provider ?? ""), r.Models?.GetValueOrDefault(role.Setting.ReviewAgent ?? "")),
            (Func<UIElement>)(() => Role(role)))));
        foreach (var role in r.Roles) strips[role.Id].Show(role.Id, Tags(r, role));
        SyncLimits(r);
        return true;
    }

    void ShowAction(ReviewState r)
    {
        var failed = r.Problems.Count > 0;
        // Spins only while a check is really on its way: the host's, or one this form asked for. Either way it is one state, so
        // the ring is not rebuilt as the check passes from the form to the host.
        var spinning = r.Busy || checking;
        var key = spinning ? "spinning" : KeyedStack.Version(r.Ready, r.Passed, failed);
        if (key == actionKey && action.Child != null) return;
        actionKey = key;
        if (spinning)
        {
            // The ring and its words sit on one line, centred on the title beside them.
            var said = Kit.Hint("正在本机核验权限…");
            said.VerticalAlignment = VerticalAlignment.Center;
            action.Child = Kit.Row(8, new ProgressRing { IsActive = true, Width = 16, Height = 16, VerticalAlignment = VerticalAlignment.Center }, said);
            return;
        }
        Button button;
        if (!r.Passed && r.Ready)
            // A check that failed, or a request that did not get through, can be run again by hand.
            button = Kit.Secondary("\uE72C", "重新检查", () => RunCheck(++checkSeq, null));
        else if (failed)
        {
            // Settings that cannot pass keep it off until they change.
            button = Kit.Secondary("\uE72C", "重新检查", () => RunCheck(++checkSeq, null));
            button.IsEnabled = false;
        }
        else
        {
            button = Kit.Primary("\uE72E", "确认并创建任务", () =>
                // The revision the user is looking at now. The host refuses if it has moved on.
                Freeze());
            button.IsEnabled = r.Passed;
        }
        action.Child = button;
    }

    // The revision last checked by itself, the latest check asked for, and whether one is on its way. The revision is a digest of
    // the review's own content: a failed check leaves it as it was, so each revision is checked by itself once.
    string? autoChecked;
    int checkSeq;
    bool checking;

    /// <summary>
    /// The local check sends nothing to a model, so it runs by itself once the scope is complete, a moment after the last
    /// change, and again after any later change. Creating the task stays the person's own press.
    /// </summary>
    void AutoCheck(ReviewState r)
    {
        // A scope that is no longer complete has nothing to check: a check still waiting for its moment is dropped.
        if (!r.Ready && checking)
        {
            checkSeq++;
            checking = false;
            // The same revision, once complete again, is checked by itself again.
            autoChecked = null;
            ShowAction(r);
            return;
        }
        // Whatever was checked before, a scope made complete again is checked by itself again.
        if (!r.Ready) autoChecked = null;
        if (!r.Ready || r.Busy || r.Passed || string.IsNullOrEmpty(r.Revision) || r.Revision == autoChecked) return;
        var revision = autoChecked = r.Revision;
        var seq = ++checkSeq;
        checking = true;
        ShowAction(r);
        _ = Task.Delay(500).ContinueWith(_ => DispatcherQueue.TryEnqueue(() => _ = RunCheck(seq, revision)));
    }

    /// <summary>
    /// Saves any limits being typed, then asks for the check, unless a newer check or press has taken over, or (for one that ran
    /// by itself) the review has moved on and will be checked in its own turn.
    /// </summary>
    async Task<bool> RunCheck(int seq, string? revision)
    {
        // Nothing is sent, not even the limits being typed, when a newer check has taken over, the form has closed, a check is
        // already running, it has passed, or the scope is no longer complete; nor, for one that ran by itself, when the review has
        // moved on, since the newer revision is checked in its own turn. A check that has lost its turn leaves the form alone.
        bool Stale() => seq != checkSeq || shell.Host.Get<ReviewState>("review") is not { } now || now.Busy || now.Passed
            || !now.Ready || revision != null && now.Revision != revision;
        if (Stale())
        {
            Settle(seq);
            return false;
        }
        checking = true;
        // A press shows at once that the check is on its way.
        if (shell.Host.Get<ReviewState>("review") is { } shown) ShowAction(shown);
        try
        {
            if (!await SavingLimits() || Stale()) return false;
            // The host's changes arrive before its answer, so by the time this returns the form already shows the check running.
            return await shell.Ask("checkReview");
        }
        catch (Exception e)
        {
            App.Problem(e);
            return false;
        }
        finally { Settle(seq); }
    }

    /// <summary>The latest check, and only it, ends the spinning it started.</summary>
    void Settle(int seq)
    {
        if (seq != checkSeq || !checking) return;
        checking = false;
        if (shell.Host.Get<ReviewState>("review") is { } now) ShowAction(now);
    }

    NumberBox? limitActions, limitMinutes;
    // What the host has, what the person last asked for, and the save on its way there. Showing the host's numbers in the
    // boxes is not the person asking for them.
    (int? Actions, int? Minutes) limitsSaid, limitsWanted;
    Task<bool>? limitsSaving;
    bool syncingLimits;
    // Each card counts as a new form: a save from an earlier one that comes back late changes nothing here.
    int limitsEpoch;

    /// <summary>
    /// How far each run may go before it stops and asks. Counted the same way for every Agent: actions and minutes. Saved when
    /// a box loses focus or a spin button is used, not on every keystroke.
    /// </summary>
    UIElement LimitsCard(ReviewState r)
    {
        var (actions, minutes) = TasksPage.LimitBoxes((int?)r.Limits?.Actions, (int?)r.Limits?.Minutes);
        (limitActions, limitMinutes) = (actions, minutes);
        limitsSaid = limitsWanted = TasksPage.ReadLimits(actions, minutes);
        limitsSaving = null;
        limitsEpoch++;
        actions.ValueChanged += (_, _) => SaveLimits();
        minutes.ValueChanged += (_, _) => SaveLimits();
        return Kit.Card(Kit.Column(8, Kit.Strong("每一轮的上限"),
            Kit.Explain("到了上限会怎样？", "用到其中一个，这一轮就停下来交给你：再给一轮、按现在的样子验收，或者停止。不填就不限。每个 Agent 都按动作数和分钟数算。"),
            Kit.Wrap(actions, minutes)));
    }

    void SaveLimits()
    {
        if (syncingLimits || limitActions == null || limitMinutes == null) return;
        var now = TasksPage.ReadLimits(limitActions, limitMinutes);
        // While a save is out, compare with what it will leave; otherwise with what the host has, so a refused save can be
        // sent again with the same numbers.
        var inFlight = limitsSaving is { IsCompleted: false };
        if (now == (inFlight ? limitsWanted : limitsSaid)) return;
        limitsWanted = now;
        limitsSaving = Send(now, inFlight ? limitsSaving : null, limitsEpoch);
    }

    /// <summary>Saves in order. A later wish replaces an earlier one that has not gone out yet.</summary>
    async Task<bool> Send((int? Actions, int? Minutes) limits, Task<bool>? earlier, int epoch)
    {
        if (earlier != null) await earlier;
        if (epoch != limitsEpoch || limits != limitsWanted || limits == limitsSaid) return true;
        if (!await shell.Ask("setLimits", TasksPage.LimitsBody(limits))) return false;
        if (epoch == limitsEpoch) limitsSaid = limits;
        return true;
    }

    /// <summary>
    /// A number typed just before checking or freezing goes to the host first, so the form that is frozen has it. A save the
    /// host refused stops the check or the freeze.
    /// </summary>
    async Task<bool> SavingLimits()
    {
        SaveLimits();
        if (limitsSaving is { IsCompleted: false } saving && !await saving) return false;
        return limitsWanted == limitsSaid;
    }

    async Task<bool> Freeze()
    {
        if (!await SavingLimits()) return false;
        // The revision the user is looking at now, after any limit was saved. The host refuses if it has moved on.
        return shell.Host.Get<ReviewState>("review") is { } shown && await shell.Ask("freezeReview", new { revision = shown.Revision });
    }

    /// <summary>The host's limits, shown in a box nobody is typing in, without counting as a change.</summary>
    void SyncLimits(ReviewState r)
    {
        (int? Actions, int? Minutes) host = ((int?)r.Limits?.Actions, (int?)r.Limits?.Minutes);
        if (limitActions == null || limitMinutes == null || host == limitsSaid || limitsSaving is { IsCompleted: false }) return;
        limitsSaid = host;
        syncingLimits = true;
        try
        {
            if (limitActions.FocusState == FocusState.Unfocused) limitActions.Value = host.Actions ?? double.NaN;
            if (limitMinutes.FocusState == FocusState.Unfocused) limitMinutes.Value = host.Minutes ?? double.NaN;
        }
        finally { syncingLimits = false; }
        limitsWanted = TasksPage.ReadLimits(limitActions, limitMinutes);
    }
    static InfoBar Bar(InfoBarSeverity severity, string title, string text) => new()
    {
        IsOpen = true, IsClosable = false, Severity = severity, Title = title, Message = text,
    };

    UIElement Status(ReviewState r)
    {
        if (r.Problems.Count > 0)
        {
            var bar = Bar(InfoBarSeverity.Error, $"有 {r.Problems.Count} 个问题要先处理", "");
            var lines = Kit.Fill(new StackPanel { Spacing = 4, Margin = new Thickness(0, 0, 0, 16) }, r.Problems.Select(p => Kit.Selectable(Res.Text("• " + p))).ToArray());
            bar.Content = lines;
            return bar;
        }
        if (r.Busy) return Bar(InfoBarSeverity.Informational, "正在本机核验权限", "这一步不会发送模型请求。");
        if (r.Passed)
        {
            var bar = Bar(InfoBarSeverity.Success, "本机权限检查通过",
                "冻结只会创建独立工作树，不会启动模型。实施和验收都由你在任务中心启动。");
            if (r.Results is { Count: > 0 } results)
                bar.Content = Kit.Fill(new StackPanel { Spacing = 4, Margin = new Thickness(0, 0, 0, 16) }, results.Select(x =>
                {
                    // What was found, in a line. How it was found shows on hover.
                    var line = Kit.Selectable(Kit.Hint(x.Text));
                    if (x.Detail is { Length: > 0 } detail) ToolTipService.SetToolTip(line, detail);
                    return line;
                }).ToArray());
            return bar;
        }
        return Bar(InfoBarSeverity.Informational, "范围已经齐全", "马上检查本机权限，这一步不会发送模型请求。");
    }

    /// <summary>Each entry by its step, as the map names it, with what was written for it.</summary>
    UIElement Entries(ReviewState r)
    {
        var panel = Kit.Column(8, Kit.Strong("所选条目"));
        foreach (var entry in r.Entries)
        {
            var title = shell.Data?.ById.TryGetValue(entry.Step, out var step) == true ? $"{entry.Step} {step!.Title}" : entry.Step;
            var note = entry.Note.Length > 0 ? Kit.Selectable(Res.Text(entry.Note, "SecondaryTextStyle")) : null;
            panel.Children.Add(Kit.Column(4, Res.Text(title), note));
        }
        return Kit.Card(panel);
    }

    UIElement Role(ReviewRole role)
    {
        var head = Kit.Wrap(Kit.Strong(role.Name), Kit.Hint(string.Join("、", role.Steps)));
        // The division in words, by job and model, following the choices below as they change.
        var setting = role.Setting;
        var reviewerJob = setting.Reviewer is "human" or "manual" or "user" or "" ? "你"
            : shell.Host.Get<ProjectState>("project")?.RoleName(setting.Reviewer) ?? setting.Reviewer;
        var duty = Kit.Duty(Kit.AgentModel(setting.Provider, setting.Model), reviewerJob, Kit.AgentModel(setting.ReviewAgent, setting.ReviewModel));
        var panel = Kit.Column(12, head, Kit.Hint(duty));
        foreach (var limit in role.Limits ?? [])
            panel.Children.Add(Bar(limit.Tone switch { "danger" => InfoBarSeverity.Error, "warn" => InfoBarSeverity.Warning, _ => InfoBarSeverity.Informational },
                limit.Tone == "danger" ? "这个 Agent 不能实施" : "验收方式说明", limit.Text));
        var s = role.Setting;
        panel.Children.Add(Kit.Fill(new WrapPanel { HorizontalSpacing = 12, VerticalSpacing = 8 },
            Choice(role, "实施 Agent", "provider", s.Provider, Agents), Model(role, "模型", "model", s.Model, s.Provider), Choice(role, "推理强度", "effort", s.Effort, Efforts)));
        panel.Children.Add(Kit.Fill(new WrapPanel { HorizontalSpacing = 12, VerticalSpacing = 8 },
            Choice(role, "验收方式", "reviewAgent", s.ReviewAgent, Reviewers), Reviewer(role, s.Reviewer),
            s.ReviewAgent == "manual" ? null : Model(role, "验收模型", "reviewModel", s.ReviewModel, s.ReviewAgent),
            s.ReviewAgent == "manual" ? null : Choice(role, "验收强度", "reviewEffort", s.ReviewEffort, Efforts)));
        var strip = strips[role.Id] = new TagStrip();
        panel.Children.Add(strip);
        return Kit.Card(panel);
    }

    // An effort is said the way the chat says it (低、中、高、极高); an agent by its name.
    static string Word(string value) => value switch
    {
        "" => "模型默认", "manual" => "人工验收", _ when Efforts.Contains(value) => Kit.EffortName(value), _ => Kit.Provider(value),
    };

    /// <summary>Who accepts the work: one of the project's roles by its name, or the user.</summary>
    ComboBox Reviewer(ReviewRole role, string value)
    {
        var project = shell.Host.Get<ProjectState>("project");
        string[] ids = [.. (project?.Roles.Keys ?? Enumerable.Empty<string>()).Order(StringComparer.Ordinal), "human"];
        // A saved value this version does not offer stays visible instead of silently becoming another one.
        var known = ids.Contains(value) ? ids : [.. ids, value];
        var box = new ComboBox
        {
            Header = "由谁验收", Width = 220, SelectedIndex = Array.IndexOf(known, value),
            ItemsSource = known.Select(id => id == "human" ? "你自己" : project?.RoleName(id) ?? id).ToList(),
        };
        AutomationProperties.SetName(box, $"{role.Name} 验收角色");
        box.SelectionChanged += (_, _) =>
        {
            if (box.SelectedIndex >= 0 && known[box.SelectedIndex] != value)
                _ = shell.Ask("setRole", new { role = role.Id, field = "reviewer", value = known[box.SelectedIndex] });
        };
        return box;
    }

    ComboBox Choice(ReviewRole role, string label, string field, string value, string[] values)
    {
        // A saved value this version does not offer stays visible instead of silently becoming another one.
        var known = values.Contains(value) ? values : [.. values, value];
        var box = new ComboBox { Header = label, Width = 160, ItemsSource = known.Select(Word).ToList(), SelectedIndex = Array.IndexOf(known, value) };
        AutomationProperties.SetName(box, $"{role.Name} {label}");
        box.SelectionChanged += (_, _) =>
        {
            if (box.SelectedIndex >= 0 && known[box.SelectedIndex] != value)
                _ = shell.Ask("setRole", new { role = role.Id, field, value = known[box.SelectedIndex] });
        };
        return box;
    }

    /// <summary>
    /// A model is picked from the ones this agent is known to have; one not on the list can still be typed. Committed when it is
    /// picked, on Enter, or when the box is left: sending each letter would rebuild the card under the cursor.
    /// </summary>
    ComboBox Model(ReviewRole role, string label, string field, string? value, string? agent)
    {
        value ??= "";
        agent ??= "";
        var known = shell.Host.Get<ReviewState>("review")?.Models?.GetValueOrDefault(agent) ?? [];
        List<string> items = known.Contains(value) || value.Length == 0 ? known : [.. known, value];
        var box = new ComboBox
        {
            Header = label, Width = 220, IsEditable = true, ItemsSource = items, PlaceholderText = "选择或输入型号",
            SelectedIndex = items.IndexOf(value), Text = value,
        };
        AutomationProperties.SetName(box, $"{role.Name} {label}");
        // What the host has, and what was last sent, so a press of Enter followed by leaving the box sends it once. Each request
        // has a number: only the latest one puts the box back, and an answer older than the one already kept changes nothing.
        var kept = value;
        var said = value;
        int sent = 0, keptAt = 0, failedAt = 0;
        // A model the host does not keep, refused or lost on the way, puts the box back as the host has it: its text and the
        // item picked, so nothing in the box can later send the refused value again.
        void Restore()
        {
            said = kept;
            box.SelectedIndex = items.IndexOf(kept);
            box.Text = kept;
        }
        async Task Save(string? text)
        {
            var model = (text ?? "").Trim();
            if (model == said) return;
            said = model;
            var mine = ++sent;
            try
            {
                if (await shell.Ask("setRole", new { role = role.Id, field, value = model }))
                {
                    if (mine > keptAt)
                    {
                        kept = model;
                        keptAt = mine;
                        // A success answered after the latest request had already failed and put the box back: show what the
                        // host kept. A later request still on its way is left alone.
                        if (failedAt == sent && failedAt > mine) Restore();
                    }
                }
                else if (mine == sent) { failedAt = mine; Restore(); }
            }
            catch (Exception e)
            {
                if (mine == sent) { failedAt = mine; Restore(); }
                App.Problem(e);
            }
        }
        // Picked from the list: what changed while the list was open is sent when it closes, so the arrow keys in a closed box
        // only move through the names, and a typed model is not swapped for an item picked earlier.
        string? picked = null;
        box.SelectionChanged += (_, _) => { if (box.IsDropDownOpen) picked = box.SelectedItem as string; };
        box.DropDownClosed += (_, _) =>
        {
            if (picked is not { } chosen) return;
            picked = null;
            _ = Save(chosen);
        };
        // Typed: kept as typed, not matched back to a name on the list.
        box.TextSubmitted += (sender, e) => { e.Handled = true; _ = Save(e.Text); };
        // Opening its own list moves focus into it; only leaving the box commits what was typed.
        box.LostFocus += (_, _) => { if (!box.IsDropDownOpen && !Contains(box)) _ = Save(box.Text); };
        return box;
    }

    List<TagItem> Tags(ReviewState r, ReviewRole role)
    {
        var candidates = role.Candidates ?? role.Files;
        var others = r.Roles.Where(x => x.Id != role.Id).ToList();
        return
        [
            new("files", "\uE8B7", "允许文件", $"{role.Files.Count}/{candidates.Count}", role.Files.Count == 0 ? "danger" : "neutral",
                role.Files.Count == 0, KeyedStack.Version(role.Files, candidates), () => Files(role, candidates)),
            new("tests", "\uE9F9", "必需测试", role.Tests.Count.ToString(), "neutral", false, KeyedStack.Version(role.Tests), () => Tests(role)),
            new("depends", "\uE8AB", "先后顺序", role.DependsOn.Count.ToString(), "neutral", false,
                KeyedStack.Version(role.DependsOn, others.Select(x => x.Id)), () => Depends(role, others)),
            new("sent", "\uE724", "发送内容", "", "neutral", false, KeyedStack.Version(role.Setting, role.Prompt, role.Reviewer), () => Sent(role)),
        ];
    }

    UIElement Files(ReviewRole role, List<string> candidates)
    {
        var panel = Kit.Column(4, Kit.Hint("这个角色只能修改勾选的文件，越界会被红线拦下。"));
        foreach (var file in candidates)
        {
            var check = new CheckBox { Content = Kit.Mono(file), IsChecked = role.Files.Contains(file), MinHeight = 28 };
            AutomationProperties.SetName(check, file);
            check.Click += async (_, _) =>
            {
                var on = check.IsChecked == true;
                if (!await shell.Ask("setScope", new { role = role.Id, file, on })) check.IsChecked = !on;
            };
            panel.Children.Add(check);
        }
        if (candidates.Count == 0) panel.Children.Add(Kit.Hint("没有可选文件。请回到待办，给这条内容补充允许修改的文件。"));
        return panel;
    }

    UIElement Tests(ReviewRole role)
    {
        var panel = Kit.Column(8);
        foreach (var test in role.Tests) panel.Children.Add(Kit.Mono(test));
        if (role.Tests.Count == 0) panel.Children.Add(Kit.Hint("没有必需测试。需要时在这里补充，执行命令在任务中心设置。"));
        var name = new TextBox { PlaceholderText = "测试名称，例如 billing-check" };
        AutomationProperties.SetName(name, $"{role.Name} 补充必需测试");
        var add = Kit.Secondary("\uE710", "添加", () => { if (name.Text.Trim().Length > 0) _ = shell.Ask("requireTest", new { role = role.Id, name = name.Text.Trim() }); });
        panel.Children.Add(Kit.Split(name, add, 8));
        return panel;
    }

    UIElement Depends(ReviewRole role, List<ReviewRole> others)
    {
        if (others.Count == 0) return Kit.Hint("只有一个角色，不用安排先后。");
        var panel = Kit.Column(4, Kit.Hint("勾选后，要等那个角色交付，这个角色才能启动。"));
        foreach (var other in others)
        {
            var check = new CheckBox { Content = other.Name, IsChecked = role.DependsOn.Contains(other.Id), MinHeight = 28 };
            check.Click += async (_, _) =>
            {
                var on = check.IsChecked == true;
                if (!await shell.Ask("setDependency", new { role = role.Id, stage = other.Id, on })) check.IsChecked = !on;
            };
            panel.Children.Add(check);
        }
        return panel;
    }

    UIElement Sent(ReviewRole role)
    {
        var s = role.Setting;
        var panel = Kit.Column(8,
            Kit.Strong($"实施 · {Kit.Provider(s.Provider)} · {s.Model}"),
            Kit.Hint("开始时发给它：要做的事、允许改的文件、角色、步骤和上一阶段的交付单。它只在这个任务自己的工作树里改。"),
            Kit.Disclosure("查看将冻结的实施提示词", () => Kit.Column(8,
                Kit.Ghost("\uE8C8", "复制提示词", () => shell.CopyText(role.Prompt, "已复制提示词")), Kit.Mono(role.Prompt))));
        if (s.ReviewAgent == "manual")
        {
            panel.Children.Add(Kit.Strong("验收 · 人工"));
            panel.Children.Add(Kit.Hint("由你在这台电脑上看交付单、改动和必需测试的结果。不会发给模型。"));
            return panel;
        }
        panel.Children.Add(Kit.Strong($"验收 · {Kit.Provider(s.ReviewAgent)} · {s.ReviewModel}"));
        panel.Children.Add(Kit.Hint("验收时发给它：阶段目标、步骤、代码、交付单和必需测试的结果。"));
        panel.Children.Add(Kit.Hint(s.ReviewAgent == "codex"
            ? "直接看代码：Codex 读当前的代码；开始前，后台服务已经确认它改不了。"
            : "只看发去的内容：另外附上业务目标、允许改的文件和实际改动（包括选中的地图改动），它打不开代码目录。"));
        return panel;
    }
}
