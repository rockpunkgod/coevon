using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;

namespace ArchMap.Views;

/// <summary>
/// The task centre. The list says which task needs a decision. An opened task says what is happening and what to do next
/// before any detail, and every action names the task and round on screen, so the host can refuse a late click.
/// </summary>
public sealed partial class TasksPage : UserControl
{
    readonly IShell shell;
    readonly Grid layout = new();
    // Rows for 待你决定 light up when what they say changes; task cards are also rebuilt for being selected, so they do it themselves.
    readonly KeyedStack cards = new(4) { HighlightWhen = key => key.StartsWith("decision:") };
    readonly Border listHost = new(), detailHost = new(), none = new();
    readonly Grid detail = new();
    readonly TextBlock listHint = Kit.Hint("");
    readonly KeyedStack top = new(12);
    readonly StackPanel stages = new() { Orientation = Orientation.Horizontal, Spacing = 8 };
    // What the task changed is open from the start; the rest says how it stands and opens when wanted.
    readonly SectionList tags = new("changes");
    readonly KeyedStack logRows = new(2, animate: false);
    readonly Border logPages = new();
    Border? logHost;
    StackPanel? logView;
    readonly Dictionary<string, string> reasons = [];
    // A manual review's verdict on each acceptance item, kept while the page refreshes: task|stage|item.
    readonly Dictionary<string, (string? Verdict, string Reason)> itemDrafts = [];
    // The task whose steps are marked on the map, if any, and the comparison the marks were drawn from.
    string? markedFor, markedVersion;
    TextBlock? infoText;
    string stageKey = "", logPageKey = "", subject = "";
    string? picked, diffAsked;
    bool narrow;

    public TasksPage(IShell shell)
    {
        this.shell = shell;
        IsTabStop = true;
        UseSystemFocusVisuals = false;
        var refresh = Kit.IconButton("\uE72C", "重新读取任务", () => _ = shell.Ask("refreshTasks"));
        var head = Kit.Split(Kit.Column(0, Res.Text("任务中心", "AppSubtitleTextBlockStyle"), listHint), refresh);
        head.Padding = new Thickness(24, 12, 8, 8);
        refresh.VerticalAlignment = VerticalAlignment.Top;
        var list = new Grid();
        list.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        list.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
        var scroll = Kit.Scroll(cards, new Thickness(16, 0, 8, 16));
        Grid.SetRow(scroll, 1);
        Kit.Fill(list, head, scroll);
        listHost.Child = list;

        var stageScroll = new ScrollViewer
        {
            Content = stages, HorizontalScrollMode = ScrollMode.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
            VerticalScrollMode = ScrollMode.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Disabled, Padding = new Thickness(0, 0, 0, 12),
        };
        AutomationProperties.SetName(stages, "阶段");
        // Blocks of the page are 24 apart. The stages keep 12 below them for a scroll bar, and give it back to the gap.
        stageScroll.Margin = new Thickness(0, 0, 0, -12);
        var content = Kit.Column(24, top, stageScroll, tags);
        content.MaxWidth = 1680;
        content.HorizontalAlignment = HorizontalAlignment.Left;
        content.Margin = new Thickness(16, 12, 24, 24);
        detailHost.Child = Kit.Scroll(content);

        layout.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(280) });
        layout.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        Grid.SetColumn(detailHost, 1);
        Grid.SetColumn(none, 1);
        Kit.Fill(layout, listHost, detailHost, none);
        Content = layout;
        SizeChanged += (_, e) =>
        {
            var now = e.NewSize.Width < 820;
            if (now == narrow) return;
            narrow = now;
            Refresh();
        };
    }

    /// <summary>Reads the tasks again and, in a wide window, opens the most urgent one, so the page starts with an answer.</summary>
    public async Task OpenedAsync()
    {
        if (!shell.Host.Connected || shell.Host.Get<ProjectState>("project") == null) return;
        if (!await shell.Ask("refreshTasks") || narrow || shell.Host.Get<TaskState>("task") != null) return;
        if (shell.Host.Get<TasksState>("tasks")?.Cards?.FirstOrDefault(c => c.Group is "running" or "waiting") is { } first)
            await shell.Ask("openTask", new { id = first.Id });
    }

    public bool ToggleTag(int index) => detailHost.Visibility == Visibility.Visible && tags.Toggle(index);

    /// <summary>Who reviews, in words: an agent by its name, a role by its name, and the user as "你".</summary>
    string Who(string? id) => id switch
    {
        null or "" => "",
        "human" or "manual" or "user" => "你",
        "codex" or "claude" or "gemini" => Kit.Provider(id),
        _ => shell.Host.Get<ProjectState>("project")?.RoleName(id) ?? id,
    };

    // ------------------------------------------------------------------ list

    public void Refresh()
    {
        var all = shell.Host.Get<TasksState>("tasks");
        var task = shell.Host.Get<TaskState>("task");
        ShowList(all, task?.Id);
        // A narrow window shows the list or the task, never both squeezed together.
        layout.ColumnDefinitions[0].Width = narrow ? new GridLength(1, GridUnitType.Star) : new GridLength(280);
        layout.ColumnDefinitions[1].Width = narrow ? new GridLength(0) : new GridLength(1, GridUnitType.Star);
        var column = narrow ? 0 : 1;
        Grid.SetColumn(detailHost, column);
        Grid.SetColumn(none, column);
        var listOnly = narrow && (task == null || backToList);
        listHost.Visibility = !narrow || listOnly ? Visibility.Visible : Visibility.Collapsed;
        detailHost.Visibility = task != null && !listOnly ? Visibility.Visible : Visibility.Collapsed;
        none.Visibility = task == null && !narrow ? Visibility.Visible : Visibility.Collapsed;
        if (task == null)
        {
            subject = "";
            // Marks on the map belong to an open task.
            if (markedFor != null) Unmark();
            var has = all?.Cards is { Count: > 0 };
            none.Child = has ? Kit.Empty("\uE7C1", "选择一个任务", "这里会显示任务的进展、证据和需要你决定的事。")
                : Kit.Empty("\uE7C1", "还没有任务", "在待办清单勾选条目，点“审阅并派工”。确认后，任务会出现在这里。",
                    Kit.Secondary("\uE9D5", "打开待办清单", () => shell.GoTo("todo")));
            UpdateInfo();
            return;
        }
        ShowTask(task);
        UpdateInfo();
    }

    bool backToList;

    void ShowList(TasksState? state, string? open)
    {
        var list = state?.Cards ?? [];
        listHint.Text = state?.Error is { } error ? $"任务读取失败：{error}" : list.Count == 0 ? "这个项目还没有任务。" : $"{list.Count} 个任务";
        var rows = new List<(string, string, Func<UIElement>)>();
        // What waits on the person comes first, tasks or not, the same list as 待你决定 in the title bar. A task is listed once:
        // one that waits on the person is its own card at the top, saying what it waits for. Each row is rebuilt only when it
        // changes, so focus stays where it is.
        var waiting = shell.Host.Get<DecisionsState>("decisions")?.Items ?? [];
        var byId = list.ToDictionary(card => card.Id);
        var decided = new Dictionary<string, DecisionItem>();
        foreach (var item in waiting)
            if (item.Target.Task is { } task && byId.ContainsKey(task)) decided.TryAdd(task, item);
        var shownFirst = waiting.Where(item => item.Target.Task is not { } task || !byId.ContainsKey(task) || decided[task] == item).ToList();
        if (shownFirst.Count > 0)
        {
            // The count is every decision, as in the title bar; a task with more than one says so on its card.
            rows.Add(("decisions", waiting.Count.ToString(), () =>
            {
                var t = Kit.Strong($"待你决定（{waiting.Count}）");
                t.Margin = new Thickness(8, 4, 0, 4);
                return t;
            }));
            foreach (var item in shownFirst)
            {
                if (item.Target.Task is { } task && byId.TryGetValue(task, out var card))
                {
                    var selected = card.Id == open;
                    var more = waiting.Count(other => other.Target.Task == task) - 1;
                    rows.Add((card.Id, KeyedStack.Version(card, selected, item, more), () => Card(card, selected, Seen(card), item, more)));
                }
                // The loaded map is part of the key: a reloaded map may rename the steps a row lists.
                else rows.Add(("decision:" + item.Key, KeyedStack.Version(item, shell.Data?.MapPath, System.Runtime.CompilerServices.RuntimeHelpers.GetHashCode(shell.Data)), () => DecisionsList.Row(shell, item)));
            }
        }
        var group = "";
        foreach (var card in list.Where(card => !decided.ContainsKey(card.Id)))
        {
            if (card.Group != group)
            {
                group = card.Group;
                var name = group switch { "running" => "进行中", "waiting" => "等你处理", "closed" => "已结束", _ => "旧版任务" };
                rows.Add(("group:" + group, name, () =>
                {
                    var t = Kit.Hint(name);
                    t.Margin = new Thickness(8, 12, 0, 4);
                    return t;
                }));
            }
            var selected = card.Id == open;
            rows.Add((card.Id, KeyedStack.Version(card, selected), () => Card(card, selected, Seen(card))));
        }
        foreach (var warning in state?.Warnings ?? [])
            rows.Add(("warning:" + warning, "", () => Kit.Selectable(Kit.Tone("warn", warning))));
        cards.Show(rows);
    }

    readonly Dictionary<string, string> cardSaid = [];

    /// <summary>Whether the task's state is new since its card was last drawn. A card is rebuilt when it is selected too; only a
    /// new state is news. What was seen is kept per map, so another project with the same task ids starts afresh.</summary>
    bool Seen(TaskCard card)
    {
        var said = KeyedStack.Version(card.Phase, card.Attempt);
        var seenKey = $"{shell.Data?.MapPath}|{card.Id}";
        var news = cardSaid.TryGetValue(seenKey, out var before) && before != said;
        cardSaid[seenKey] = said;
        return news;
    }

    /// <param name="waits">What the task waits on the person for, when it does: said on the card, and opened by it.</param>
    /// <param name="more">How many other decisions the same task waits for.</param>
    ToggleButton Card(TaskCard card, bool selected, bool news = false, DecisionItem? waits = null, int more = 0)
    {
        var state = card.Phase is { } phase ? Kit.Pill(card.Tone, phase) : Kit.Pill("neutral", "只能查看记录");

        // A task goes by what it is about. Its id only tells programs apart, so it is the automation id and not on the page.
        var name = card.Title is { Length: > 0 } title ? Kit.Strong(title, wrap: false) : Kit.Mono(card.Id, wrap: false);
        name.TextTrimming = TextTrimming.CharacterEllipsis;
        name.IsTextSelectionEnabled = false;
        TextBlock? origin = null;
        if (card.Requirements is { Count: > 0 } wanted)
        {
            origin = Kit.Hint($"需求：{wanted[0].Goal}{(wanted.Count > 1 ? $" 等 {wanted.Count} 条" : "")}", wrap: false);
            origin.TextTrimming = TextTrimming.CharacterEllipsis;
        }
        // The card's content sits on its own border, which is what lights up when the task's state changes.
        var content = new Border
        {
            CornerRadius = new CornerRadius(4), Padding = new Thickness(4, 2, 4, 2), Margin = new Thickness(-4, -2, -4, -2),
            Child = Kit.Column(4, name, origin, Kit.Wrap(state, card.Attempt is { } n ? Kit.Hint($"第 {n} 轮") : null),
                waits != null ? Kit.Tone(waits.Tone, more > 0 ? $"{waits.Title}（还有 {more} 件）" : waits.Title) : null),
        };
        var button = new ToggleButton
        {
            Content = content, IsChecked = selected, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch,
            Padding = new Thickness(12), CornerRadius = new CornerRadius(8),
        };
        AutomationProperties.SetName(button, $"{card.Title ?? card.Id} {card.Phase ?? "旧版任务"}{(origin != null ? " " + origin.Text : "")}"
            + (waits != null ? $"，待你决定：{waits.Title}" + (more > 0 ? $"，还有 {more} 件" : "") : ""));
        AutomationProperties.SetAutomationId(button, card.Id);
        // A new state for a task the page is already showing: the card fades back in once.
        if (news && IsLoaded) Moves.WhenShown(content, () => Moves.Changed(content));
        button.Click += async (_, _) =>
        {
            button.IsChecked = true;
            backToList = false;
            // A task that waits on the person opens where the decision is, as 待你决定 in the title bar does.
            // The list is drawn again for where that leads, so the card does not stay pressed on its own.
            if (waits != null) { button.IsChecked = selected; shell.OpenDecision(waits); return; }
            if (shell.Host.Get<TaskState>("task")?.Id == card.Id) Refresh();
            else if (!await shell.Ask("openTask", new { id = card.Id })) button.IsChecked = selected;
        };
        return button;
    }

    // ------------------------------------------------------------------ one task

    StageView? Stage(TaskState t) => t.Stages?.FirstOrDefault(s => s.Id == picked) ?? t.Stages?.FirstOrDefault(s => s.Id == t.Suggested) ?? t.Stages?.FirstOrDefault();

    /// <summary>Buttons that call this show that they are working and shake when the host refuses.</summary>
    Task<bool> Run(TaskState t, object run) => shell.Ask("runTask", new { seen = new { task = t.Id, attempt = t.Attempt }, run });

    void ShowTask(TaskState t)
    {
        var now = $"{t.Id}|{t.Attempt}";
        if (now != subject)
        {
            subject = now;
            picked = pendingPick is { } wanted && wanted.Task == t.Id && t.Stages?.Any(s => s.Id == wanted.Stage) == true ? wanted.Stage : null;
            pendingPick = null;
            diffAsked = null;
            backToList = false;
            logRows.Clear();
            // The host forgets one task's test results when another opens, so a task opened again reads them again.
            testsAsked = testsFailed = testsSent = null;
        }
        // Marks belong to one task: another task clears them, something else drawn over the map ends them, and a newer comparison of
        // the marked task replaces them. The map is redrawn only when the marks change.
        // A new round has no comparison yet, so the last round's marks go too.
        if (markedFor != null && (markedFor != t.Id || RunOverlay.Marks == null || t.Compare is not { Pending: false })) Unmark();
        else if (markedFor == t.Id && t.Compare is { Pending: false } compare && KeyedStack.Version(compare) != markedVersion)
        {
            var marks = Marks(compare);
            if (marks.Count == 0) Unmark();
            else
            {
                markedVersion = KeyedStack.Version(compare);
                RunOverlay.SetMarks(marks);
            }
        }
        var stage = Stage(t);
        var rows = new List<(string, string, Func<UIElement>)>
        {
            ("head", KeyedStack.Version(narrow, t.Id, t.Title, t.Attempt, t.Phase, t.Tone, t.Path, t.Base, t.Legacy, t.Merged, t.Running?.Id), () => Head(t)),
            ("now", KeyedStack.Version(t.Id, t.Attempt, t.Next, t.Running, t.Outcome, t.Merge != null, t.Receipt, t.Merged, t.AcceptBlocked, t.ReviewBlocked,
                stage?.Id, stage?.Guidance, stage?.StartBlocked, stage?.Expected, stage?.ReviewProvider, stage?.Provider, stage?.Model, stage?.Reviewer, t.Legacy,
                t.Revert != null, t.CanPrepareRevert, t.Phase), () => Now(t, stage)),
        };
        if (t.Requirements is { Count: > 0 } origins)
            rows.Insert(1, ("origin", KeyedStack.Version(t.Id, origins.Select(o => KeyedStack.Version(o.Goal, o.Version, o.Items))), () => Origin(origins)));
        // What the task has cost so far. Not in the "now" card, which a screen reader follows, so a running count is not read out.
        if (t.Usage is { Text.Length: > 0 } usage) rows.Add(("usage", usage.Line + "|" + usage.Text, () => Usage(usage)));
        if (t.Merge is { } merge) rows.Add(("merge", KeyedStack.Version(t.Id, t.Attempt, merge), () => Merge(t, merge)));
        if (t.Revert is { } revert) rows.Add(("revert", KeyedStack.Version(t.Id, t.Attempt, revert), () => Revert(t, revert)));
        top.Show(rows);
        ShowStages(t, stage);
        ShowLog(t);
        // A running task's activity is open too, so each action can be followed as it happens.
        tags.Show(now, stage == null ? LegacyTags(t) : Tags(t, stage), t.Running != null ? "log" : null);
        // A stage waiting for the person's own review opens at that form, once.
        if (stage is { Expected: "review", ReviewProvider: "manual" } && t.Running == null && reviewOpened != $"{subject}|{stage.Id}")
        {
            reviewOpened = $"{subject}|{stage.Id}";
            tags.OpenTag("review");
        }
        AskForDiff(t);
    }

    /// <summary>Reads the difference once per round, so the page opens with the real changes instead of a button.</summary>
    void AskForDiff(TaskState t)
    {
        var key = $"{subject}|{t.Log?.Rows.FirstOrDefault()?.Seq}";
        if (t.Changes != null || t.Running != null || diffAsked == key || !shell.Host.Connected) return;
        diffAsked = key;
        _ = shell.Ask("taskDiff");
    }

    Grid Head(TaskState t)
    {
        var title = Kit.Wrap();
        if (narrow) title.Children.Add(Kit.IconButton("\uE72B", "返回任务列表", () => { backToList = true; Refresh(); }));
        // The heading says what the task is about. Where its files are is an action in the menu, not a line to read.
        var id = Res.Text(t.Title is { Length: > 0 } ? t.Title : t.Id, "AppSubtitleTextBlockStyle", wrap: false);
        id.TextTrimming = TextTrimming.CharacterEllipsis;
        Kit.Fill(title, id, Kit.Pill(t.Tone, t.Phase ?? "旧版任务"), t.Attempt > 0 ? Kit.Hint($"第 {t.Attempt} 轮") : null);
        foreach (var child in title.Children.OfType<FrameworkElement>()) child.VerticalAlignment = VerticalAlignment.Center;

        var code = Kit.IconButton("\uE943", "用 VS Code 打开任务工作树", () => _ = shell.Ask("openEditor"));
        var folder = Kit.IconButton("\uE838", "在资源管理器中打开", () =>
        {
            if (!Directory.Exists(t.Path)) { shell.ShowMessage("工作树文件夹已不存在。", error: true); return; }
            System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(t.Path) { UseShellExecute = true });
        });
        var menu = new MenuFlyout { Placement = FlyoutPlacementMode.BottomEdgeAlignedRight };
        void Add(string glyph, string text, Action act, bool on = true)
        {
            var item = new MenuFlyoutItem { Text = text, Icon = Kit.Icon(glyph), IsEnabled = on };
            item.Click += (_, _) => act();
            menu.Items.Add(item);
        }
        var idle = t.Running == null;
        Add("\uE8C8", "复制工作树路径", () => shell.CopyText(t.Path, "已复制工作树路径"));
        Add("\uE9D5", "任务提问、地图提案与函数归类", () => _ = ActivityAsync());
        if (!t.Legacy)
        {
            Add("\uE8AB", "阶段接力…", () => _ = HandoffAsync(t), idle && !t.Receipt && !t.Merged);
            Add("\uE7A7", "退回并新开一轮…", () => _ = RetryAsync(t), idle && !t.Merged);
            menu.Items.Add(new MenuFlyoutSeparator());
            Add("\uE8C8", "复制任务摘要", () => Run(t, new { action = "export" }), idle);
            Add("\uE71B", "外部台账引用…", () => _ = BoardAsync(t), idle);
        }
        else Add("\uE81C", "历史任务记录", () => _ = InfoAsync(null));
        var more = Kit.IconButton("\uE712", "更多任务操作", () => { });
        more.Flyout = menu;
        return Kit.Split(title, Kit.Row(0, code, folder, more));
    }

    /// <summary>The requirement this task was sent out for, which version of it, and what part of it this task does.</summary>
    /// <remarks>The requirement is quoted: body size, regular weight and the secondary colour, so the task's own name leads.</remarks>
    static StackPanel Origin(List<TaskRequirement> origins) => Kit.Column(12, origins.Select(o =>
    {
        var quote = new Border { Style = Res.Style("QuoteStyle"), Child = Kit.Selectable(Res.Text(o.Goal, "SecondaryTextStyle")) };
        return (UIElement)Kit.Column(4, Kit.Hint($"来自需求 · 第 {o.Version} 版"), quote,
            o.Items.Count > 0 ? Kit.Hint("这个任务做：" + string.Join("、", o.Items)) : null);
    }).ToArray());

    /// <summary>What is happening and the one thing to do about it.</summary>
    Border Now(TaskState t, StageView? stage)
    {
        var tone = stage?.Guidance.Tone ?? "neutral";
        var title = stage?.Guidance.Title ?? "这是旧版任务";
        var hint = stage?.Guidance.Hint ?? "可以查看它的记录和当前差异，不能在这里继续执行。";
        var heading = Kit.Wrap(Kit.Pill(tone, "现在"), Kit.Strong(title));
        var text = Kit.Column(4, heading, Res.Text(hint, "SecondaryTextStyle"));
        if (t.Running is { } running)
            text.Children.Add(Kit.Hint(running.Current ?? (running.Stoppable ? "还没有收到新的动作" : "这一步很快，需要完整执行，不能中途停止。")));
        if (t.Outcome is { } outcome)
        {
            // The state is beside the task's name already; the outcome is said here only when it says something more.
            if (outcome.Text != t.Phase) text.Children.Add(Kit.Wrap(Kit.Pill(outcome.Tone, outcome.Text)));
            if (outcome.Reason is { Length: > 0 } reason) text.Children.Add(Kit.Selectable(Res.Text(reason)));
        }
        var actions = Actions(t, stage);
        FrameworkElement body = text;
        if (actions.Children.Count > 0)
        {
            actions.VerticalAlignment = VerticalAlignment.Center;
            body = narrow ? Kit.Column(12, text, actions) : Kit.Split(text, actions, 16);
        }
        var card = Kit.Card(body);
        AutomationProperties.SetLiveSetting(card, Microsoft.UI.Xaml.Automation.Peers.AutomationLiveSetting.Polite);
        // The first task anyone opens says where their part is. The tip points at the heading, so the buttons stay clear, and
        // waits for the layout so the heading has a size.
        card.Loaded += (_, _) => DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
            shell.Tip("task", heading, "现在该做的事", "下一步该谁、按哪个按钮，都写在这里。每一步都要你点头才会往下走。")));
        return card;
    }

    StackPanel Actions(TaskState t, StageView? stage)
    {
        var row = Kit.Row(8);
        if (stage == null || t.Merge != null) return row;
        if (t.Running is { } running)
        {
            if (running.Stoppable)
            {
                var stop = Kit.Secondary("\uE71A", running.Stopping ? "正在停止…" : "停止并保留工作树", () => shell.Ask("stopTask", new { task = t.Id }));
                stop.IsEnabled = !running.Stopping;
                row.Children.Add(stop);
            }
            return row;
        }
        switch (t.Next)
        {
            case "recover":
                row.Children.Add(Kit.Primary("\uE895", "核对未结束的执行", () => Run(t, new { action = "recover" })));
                break;
            case "rework":
                row.Children.Add(Kit.Primary("\uE7A7", "新开一轮…", () => _ = RetryAsync(t)));
                break;
            case "accept":
                // Verifying the receipt is part of reviewing what will be merged: one press does both, in one operation of the
                // host, and the merge itself stays a separate confirmation.
                row.Children.Add(Kit.Blocked(Kit.Primary("\uE8A5", "审阅合入内容", () => AcceptAsync(t)), t.AcceptBlocked));
                break;
            case "merge" or "resolve":
                row.Children.Add(Kit.Primary("\uE8A5", "审阅合入内容", () => Run(t, new { action = "prepareMerge" })));
                break;
            case "done":
                if (Revertable(t))
                    row.Children.Add(Kit.Secondary("\uE7A7", "撤回这次合入…", () => Run(t, new { action = "prepareRevert" }),
                        "先准备一个还原提交给你审，你确认后才会改动目标分支"));
                row.Children.Add(Kit.Secondary("\uE9D5", "打开待办清单", () => shell.GoTo("todo")));
                break;
            case "start" or "review" when stage.Expected == null && stage.StartBlocked != null:
                if (t.Suggested is { } next && next != stage.Id)
                    row.Children.Add(Kit.Secondary("\uE72A", $"转到 {t.Stages?.FirstOrDefault(x => x.Id == next)?.Role ?? next}", () => Pick(t, next)));
                else row.Children.Add(Kit.Hint(stage.StartBlocked));
                break;
            case "start" or "review" when stage.Expected != "review" && stage.StartBlocked == null:
                row.Children.Add(Kit.Primary("\uE768", $"启动 {Kit.Provider(stage.Provider)}", () => Run(t, new { action = "implement", stage = stage.Id }),
                    $"{stage.Role} · {Kit.Provider(stage.Provider)} / {stage.Model}"));
                break;
            case "review" when stage.Expected == "review":
                if (stage.ReviewProvider != "manual")
                    row.Children.Add(Kit.Blocked(Kit.Primary("\uEA18", "启动独立验收", () => Run(t, new { action = "review", stage = stage.Id })), t.ReviewBlocked));
                if (stage.ReviewProvider is null or "manual")
                    row.Children.Add(stage.ReviewProvider == null
                        ? Kit.Secondary("\uE77B", "人工验收", () => tags.OpenTag("review"))
                        : Kit.Primary("\uE77B", "进行人工验收", () => tags.OpenTag("review")));
                break;
        }
        return row;
    }

    void Pick(TaskState t, string stage)
    {
        picked = stage;
        ShowTask(shell.Host.Get<TaskState>("task") ?? t);
    }

    /// <summary>A waiting decision names a stage: show that one once the task it belongs to is open.</summary>
    public void PickStage(string task, string stage)
    {
        // The task may already be open, or open a moment later: either way the stage is shown, and a narrow window leaves the list.
        backToList = false;
        if (shell.Host.Get<TaskState>("task") is { } t && t.Id == task && subject == $"{t.Id}|{t.Attempt}" && t.Stages?.Any(s => s.Id == stage) == true)
        {
            pendingPick = null;
            picked = stage;
            Refresh();
        }
        else pendingPick = (task, stage);
    }

    (string Task, string Stage)? pendingPick;

    void ShowStages(TaskState t, StageView? selected)
    {
        var list = t.Stages ?? [];
        var key = KeyedStack.Version(subject, selected?.Id,
            list.Select(s => (object)new { s.Id, s.Role, s.State, s.Tone, s.Provider, s.Model, s.Reviewer, s.ReviewProvider, s.ReviewModel }));
        // A stage's usage grows while it runs. It is a tooltip, updated in place, so the row is not rebuilt for every action.
        void Tips()
        {
            foreach (var button in stages.Children.OfType<ToggleButton>())
            {
                var s = list.FirstOrDefault(x => "stage-" + x.Id == AutomationProperties.GetAutomationId(button));
                var usage = s?.Usage is { Text.Length: > 0 } u ? $"这个阶段的用量：{u.Text}" : null;
                ToolTipService.SetToolTip(button, usage);
                AutomationProperties.SetHelpText(button, usage ?? "");
            }
        }
        if (key == stageKey) { Tips(); return; }
        stageKey = key;
        var hadFocus = stages.Children.OfType<ToggleButton>().Any(b => b.FocusState != FocusState.Unfocused);
        stages.Children.Clear();
        for (var i = 0; i < list.Count; i++)
        {
            var s = list[i];
            if (i > 0)
            {
                var arrow = Kit.QuietIcon("\uE76C", 12);
                arrow.VerticalAlignment = VerticalAlignment.Center;
                stages.Children.Add(arrow);
            }
            // Each stage names its job, the model that does it and who accepts it with which model.
            var doer = Kit.AgentModel(s.Provider, s.Model);
            var checker = Kit.AgentModel(s.ReviewProvider, s.ReviewModel);
            var job = Who(s.Reviewer);
            var accepts = checker switch { "" => null, "你" => "验收：你", _ => job.Length > 0 && job != "你" ? $"验收：{job}（{checker}）" : $"验收：{checker}" };
            // The role is told by its icon and name; colour is for the stage's state.
            var role = Kit.QuietIcon(Kit.RoleGlyph(s.Role));
            role.VerticalAlignment = VerticalAlignment.Center;
            AutomationProperties.SetAccessibilityView(role, Microsoft.UI.Xaml.Automation.Peers.AccessibilityView.Raw);
            var content = Kit.Column(4, Kit.Row(8, role, Kit.Strong($"{i + 1}  {s.Role}", wrap: false)), Kit.Row(8, Kit.Pill(s.Tone, s.State), Kit.Hint(doer, wrap: false)),
                accepts != null ? Kit.Hint(accepts, wrap: false) : null);
            var button = new ToggleButton
            {
                Content = content, IsChecked = s.Id == selected?.Id, Padding = new Thickness(12), CornerRadius = new CornerRadius(8),
                HorizontalContentAlignment = HorizontalAlignment.Left, MinWidth = 168,
            };
            var duty = Kit.Duty(doer, job, checker);
            AutomationProperties.SetName(button, $"阶段 {s.Role} {s.State}，{duty}");
            ToolTipService.SetToolTip(button, $"{s.Role}：{duty}");
            AutomationProperties.SetAutomationId(button, "stage-" + s.Id);
            button.Click += (_, _) => { button.IsChecked = true; Pick(t, s.Id); };
            stages.Children.Add(button);
            if (hadFocus && s.Id == selected?.Id) DispatcherQueue.TryEnqueue(() => App.Guard(() => button.Focus(FocusState.Programmatic)));
        }
        stages.Visibility = list.Count > 0 ? Visibility.Visible : Visibility.Collapsed;
        Tips();
    }

    // ------------------------------------------------------------------ tags

    List<TagItem> LegacyTags(TaskState t) =>
        [new("changes", "\uE8A5", "改动文件", t.Changes is { } c ? Files(c.Files.Count) : "", "neutral", false, KeyedStack.Version(t.Changes), () => Changes(t, null))];

    static string Files(int n) => n == 0 ? "没有改动" : $"{n} 个文件";

    List<TagItem> Tags(TaskState t, StageView s)
    {
        var red = t.Redlines;
        var failed = red?.Rows?.Any(r => r.Result == "failed") == true || red?.State == "error";
        var stale = red?.Rows?.Any(r => r.Result == "stale") == true;
        var files = t.Changes?.Files.Count ?? s.Delivery?.Files.Count;
        // "没有越界" is said only after the host has checked it.
        var changed = files is { } n ? red?.Scope switch { "clean" => $"{Files(n)}，没有越界", "violated" => $"{Files(n)}，有越界", _ => Files(n) }
            : t.Running != null ? "执行中" : "还没有";
        var tests = t.Tests?.GetValueOrDefault(s.Id);
        var log = t.Log?.Rows.Count ?? 0;
        var manual = s.Expected == "review" && s.ReviewProvider is null or "manual";
        var review = s.Review is { } r ? r.Passed ? "通过" : "退回" : manual ? "等你验收" : "还没验收";
        var id = s.Id;
        // Three groups, in the order a person goes through a task: how it is going, what to check, and what it was set up with.
        const string Progress = "进展", Check = "核对", Setup = "设置";
        return
        [
            new("log", "\uE9D9", "活动流", log == 0 ? "还没有记录" : t.Log is { Pages: > 1 } pages ? $"共 {pages.Pages} 页" : $"{log} 条", t.Running != null ? "accent" : "neutral", false,
                subject, Log, Progress),
            new("delivery", "\uE7B8", "交付单", s.Delivery != null ? "已交付" : "还没交付", s.Delivery != null ? "success" : "neutral", false,
                KeyedStack.Version(id, s.Delivery), () => Delivery(s), Progress),
            new("changes", "\uE8A5", "改动文件", changed, red?.Scope switch { "violated" => "danger", "clean" => "success", _ => "neutral" }, red?.Scope == "violated",
                KeyedStack.Version(id, t.Changes, s.Delivery?.Files, t.Running != null), () => Changes(t, s), Check),
            new("review", "\uEA18", "验收证据", review, s.Review is { } done ? done.Passed ? "success" : "danger" : manual ? "warn" : "neutral", s.Review?.Passed == false,
                KeyedStack.Version(id, s.Review, manual, t.Stamp, t.ReviewBlocked, t.Running != null), () => Review(t, s, manual), Check),
            new("redlines", "\uE730", "红线", red?.State switch
                {
                    "ready" when red.Passed == red.Total => $"{red.Total} 条都通过",
                    "ready" => $"{red.Total} 条里 {red.Passed} 条通过",
                    "error" => "核对失败", "checking" => "核对中", _ => "待核对",
                },
                failed ? "danger" : stale ? "warn" : red?.State == "ready" && red.Passed == red.Total ? "success" : "neutral", failed || stale,
                KeyedStack.Version(red), () => Redlines(red), Check),
            new("tests", "\uE9F9", "必需测试", s.RequiredTests.Count == 0 ? "没有" : $"{s.RequiredTests.Count} 项", "neutral", false,
                KeyedStack.Version(id, s.RequiredTests, tests, t.Running != null, testsFailed, testsSent), () => Tests(t, s, tests), Check),
            new("acceptance", "\uE9D5", "逐条验收", AcceptanceCount(t.Acceptance), AcceptanceTone(t.Acceptance),
                t.Acceptance?.Rows.Any(r => r.Status == "failed") == true, KeyedStack.Version(t.Acceptance), () => AcceptanceCard(t), Check),
            new("compare", "\uE8EF", "步骤对照", t.Compare switch
                {
                    null => "还没对照", { Pending: true } => "对照中", { Extra.Count: > 0 } c => $"{c.Extra.Count} 步在计划外", _ => "都在计划内",
                },
                t.Compare?.Extra.Count > 0 ? "warn" : "neutral", false, KeyedStack.Version(t.Id, t.Compare, markedFor == t.Id), () => CompareCard(t), Check),
            new("frozen", "\uE72E", "冻结参数", "派工时定下，不再变化", "neutral", false, KeyedStack.Version(s, t.PlanBase), () => Frozen(t, s), Setup),
        ];
    }

    // ------------------------------------------------------------------ acceptance items and what the task changed

    static readonly (string Value, string Label)[] Verdicts =
        [("passed", "通过"), ("failed", "未通过"), ("not_applicable", "与本阶段无关"), ("unverifiable", "无法核验")];

    static string VerdictLabel(string? verdict) => Verdicts.FirstOrDefault(v => v.Value == verdict).Label ?? "还没有结论";

    static (string Tone, string Label) Status(string status) => status switch
    {
        "passed" => ("success", "通过"),
        "failed" => ("danger", "未通过"),
        "needs_reason" => ("warn", "签收时要写理由"),
        "waived" => ("neutral", "已写理由"),
        _ => ("neutral", "还缺结论"),
    };

    static string AcceptanceCount(AcceptanceView? a)
    {
        if (a is not { Applies: true, Rows.Count: > 0 }) return "没有";
        var done = a.Rows.Count(r => r.Status is "passed" or "waived");
        return done == a.Rows.Count ? $"{a.Rows.Count} 条都已核对" : $"{a.Rows.Count} 条里 {done} 条已核对";
    }

    static string AcceptanceTone(AcceptanceView? a) => a is not { Applies: true, Rows.Count: > 0 } ? "neutral"
        : a.Rows.Any(r => r.Status == "failed") ? "danger"
        : a.Rows.All(r => r.Status is "passed" or "waived") ? "success"
        : a.Rows.Any(r => r.Status == "needs_reason") ? "warn" : "neutral";

    /// <summary>Every acceptance item of the requirement, what each stage concluded on it and why.</summary>
    static UIElement AcceptanceCard(TaskState t)
    {
        if (t.Acceptance is not { Applies: true } a)
            return Kit.Hint("这条任务没有逐条验收：它来自手写的待办、技术计划或升级之前的版本。签收只看各阶段的验收结论。");
        var panel = Kit.Column(16, Kit.Explain("怎么算通过？", "至少一个阶段判为通过，并且没有阶段判为不通过，这一条才算通过。各阶段都判为无关或无法核验的，签收时要写明理由。"));
        foreach (var row in a.Rows)
        {
            var (tone, label) = Status(row.Status);
            var item = Kit.Column(4, Kit.Wrap(Kit.Pill(tone, label), Kit.Strong($"第 {row.Key} 条")), Kit.Selectable(Res.Text(row.Text)));
            if (row.Stages.Count == 0) item.Children.Add(Kit.Hint("还没有阶段给出结论。"));
            foreach (var v in row.Stages)
                item.Children.Add(Kit.Selectable(Kit.Hint($"{v.Role}：{VerdictLabel(v.Verdict)}{(v.Reason.Length > 0 ? " · " + v.Reason : "")}")));
            panel.Children.Add(item);
        }
        return panel;
    }

    static Dictionary<string, string> Marks(StepsCompare c)
    {
        var marks = new Dictionary<string, string>();
        foreach (var id in c.Planned) marks[id] = c.Touched.Contains(id) ? RunOverlay.MarkDone : RunOverlay.MarkPlanned;
        foreach (var id in c.Extra) marks[id] = RunOverlay.MarkExtra;
        return marks;
    }

    void Unmark()
    {
        markedFor = markedVersion = null;
        if (RunOverlay.Marks != null) RunOverlay.SetMarks(null);
    }

    /// <summary>The steps the task planned to change against the ones it did change. Outside the plan is a notice, not a block.</summary>
    UIElement CompareCard(TaskState t)
    {
        if (t.Compare is not { } c) return Kit.Hint("交付以后，这里对照计划要动和实际动到的步骤。");
        if (c.Pending) return Kit.Hint("正在对照实际动到的步骤…");
        var data = shell.Data;
        UIElement Group(string label, string tone, List<string> ids)
        {
            var chips = Kit.Wrap(ids.Select(id => (UIElement)Kit.Ghost(null, data?.Has(id) == true ? $"{id} {data.Title(id)}" : id, () =>
            {
                if (shell.Data?.Has(id) != true) return;
                shell.Select(new[] { id });
                shell.Reveal(id);
            }, "在地图上找到这一步")).ToArray());
            return Kit.Column(4, Kit.Wrap(Kit.Pill(tone, label), Kit.Hint($"{ids.Count} 步")), ids.Count > 0 ? chips : Kit.Hint("没有。"));
        }
        var done = c.Planned.Where(c.Touched.Contains).ToList();
        var untouched = c.Planned.Where(id => !c.Touched.Contains(id)).ToList();
        var marked = markedFor == t.Id;
        var marks = Marks(c);
        var toggle = Kit.Secondary("\uE81E", marked ? "取消地图上的标记" : "到地图上看这些步骤", () =>
        {
            // Marking shows the map, where the marks are; clearing them stays here.
            if (markedFor == t.Id) { Unmark(); Refresh(); return; }
            markedFor = t.Id;
            markedVersion = KeyedStack.Version(c);
            RunOverlay.SetMarks(marks);
            Refresh();
            shell.GoTo("graph");
        });
        toggle.IsEnabled = marked || marks.Count > 0;
        return Kit.Column(16,
            Group(RunOverlay.MarkExtra, c.Extra.Count > 0 ? "warn" : "neutral", c.Extra),
            Group(RunOverlay.MarkDone, "accent", done),
            Group(RunOverlay.MarkPlanned, "neutral", untouched),
            Kit.Explain("计划外会怎样？", "计划外动到的步骤只是提示，不会拦下签收；改了不该改的文件，仍然按红线处理。"),
            Kit.Wrap(toggle));
    }

    /// <summary>
    /// Signing off, then preparing the merge form in the same host operation. Items that every stage found unrelated or could not
    /// check need the person's reason first; the host refuses anything else that is missing and says which item.
    /// </summary>
    async Task<bool> AcceptAsync(TaskState shown)
    {
        // The button may have been drawn before the latest verdicts arrived; decide on what the host says now.
        var t = shell.Host.Get<TaskState>("task") is { } latest && latest.Id == shown.Id ? latest : shown;
        var open = t.Acceptance?.Rows.Where(r => r.Status == "needs_reason").ToList() ?? [];
        if (open.Count == 0) return await Run(t, new { action = "accept", prepare = true });
        var boxes = open.Select(r => (Row: r, Box: new TextBox
        {
            Header = $"第 {r.Key} 条：{r.Text}", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 56,
            PlaceholderText = "为什么这一条可以不经验证就签收",
        })).ToList();
        var dialog = new ContentDialog
        {
            Title = "这几条没有经过验证，签收要写理由", PrimaryButtonText = "写好理由并签收", CloseButtonText = "取消", DefaultButton = ContentDialogButton.Close,
            IsPrimaryButtonEnabled = false,
            Content = Kit.Scroll(Kit.Column(12, new UIElement[] { Kit.Hint("各阶段都判为与本阶段无关或无法核验。写明理由后才能签收，理由会记进任务记录。") }
                .Concat(boxes.Select(b => (UIElement)b.Box)).ToArray()), new Thickness(0, 0, 12, 0)),
        };
        foreach (var (_, box) in boxes)
            box.TextChanged += (_, _) => dialog.IsPrimaryButtonEnabled = boxes.All(b => b.Box.Text.Trim().Length > 0);
        if (await shell.ShowDialog(dialog) != ContentDialogResult.Primary) return false;
        return await Run(t, new { action = "accept", prepare = true, waivers = boxes.Select(b => new { key = b.Row.Key, reason = b.Box.Text.Trim() }).ToList() });
    }

    /// <summary>The log is one control moved between sections, so new rows never rebuild the old ones.</summary>
    UIElement Log()
    {
        // Once its old section has closed, Parent is null even though the two are still attached, so the holder is remembered.
        if (logHost != null) logHost.Child = null;
        // Each row's source says on hover whether it was checked or only reported; the page does not explain it every time.
        logView ??= Kit.Column(8, logPages, logRows);
        return logHost = new Border { Child = logView };
    }

    (StackPanel Row, Button First, Button Newer, TextBlock Where, Button Older, Button Last)? pager;
    bool paging;

    /// <summary>A pager like any other: arrows to the newest, newer, older and oldest records, and which page of how many.</summary>
    (StackPanel Row, Button First, Button Newer, TextBlock Where, Button Older, Button Last) Pager()
    {
        if (pager is { } built) return built;
        Button Page(string glyph, string name, string page) => Kit.IconButton(glyph, name, () => _ = Turn(page));
        var where = Kit.Hint("", wrap: false);
        where.VerticalAlignment = VerticalAlignment.Center;
        var first = Page("\uE892", "最新记录", "latest");
        var newer = Page("\uE76B", "较新记录", "newer");
        var older = Page("\uE76C", "较早记录", "older");
        var last = Page("\uE893", "最初记录", "earliest");
        pager = (Kit.Row(4, first, newer, where, older, last), first, newer, where, older, last);
        return pager.Value;
    }

    // A press while a page is on its way is let go, rather than greying the arrows out from under the keyboard focus.
    async Task Turn(string page)
    {
        if (paging) return;
        paging = true;
        try { await shell.Ask("taskLog", new { page }); }
        catch (Exception e) { App.Problem(e); }
        finally
        {
            paging = false;
            logPageKey = "";
            if (shell.Host.Get<TaskState>("task") is { } now) ShowLog(now);
        }
    }

    void ShowLog(TaskState t)
    {
        var log = t.Log;
        var key = KeyedStack.Version(subject, log?.Newer, log?.Older, log?.Page, log?.Pages);
        if (key != logPageKey)
        {
            logPageKey = key;
            var pager = Pager();
            if (log is { Newer: false, Older: false } or null) logPages.Child = null;
            else
            {
                pager.First.IsEnabled = pager.Newer.IsEnabled = log.Newer;
                pager.Older.IsEnabled = pager.Last.IsEnabled = log.Older;
                pager.Where.Text = log.Pages > 0 && log.Page > 0 ? $"第 {log.Page} 页，共 {log.Pages} 页" : "";
                if (logPages.Child != pager.Row) logPages.Child = pager.Row;
            }
        }
        var rows = log?.Rows ?? [];
        // The empty line says whether a first action is on its way; its words are its version, so it changes with them.
        var empty = t.Running != null ? "正在等待第一条动作记录" : "还没有记录";
        logRows.Show(rows.Count == 0
            ? [("empty", empty, () => Kit.Hint(empty))]
            : rows.Select(row => (row.Seq.ToString(), KeyedStack.Version(row), (Func<UIElement>)(() => Row(row)))));
    }

    static UIElement Row(LogRow row)
    {
        var icon = Kit.QuietIcon(Kit.Glyph(row.Icon));
        icon.VerticalAlignment = VerticalAlignment.Top;
        icon.Margin = new Thickness(0, 4, 0, 0);
        var head = Kit.Wrap(Kit.Strong(row.Title));
        if (row.Outcome is { } outcome) head.Children.Add(Kit.Pill(outcome.Tone, outcome.Text));
        else if (row.Live) head.Children.Add(Kit.Pill("accent", "进行中"));
        var body = Kit.Column(4, head);
        if (row.Detail is { Length: > 0 } text) body.Children.Add(Kit.Selectable(row.Code ? Kit.Mono(text) : Res.Text(text, "SecondaryTextStyle")));
        if (row.Files.Count > 0) body.Children.Add(Kit.Mono(string.Join("\n", row.Files) + (row.MoreFiles > 0 ? $"\n另有 {row.MoreFiles} 个文件" : "")));
        // Who did it is not a state, so the tag is quiet; only what nobody checked ("Agent 说") keeps its warning.
        var source = Kit.Pill(row.Source.Tone == "warn" ? "warn" : "neutral", row.Source.Text, row.Source.Hint);
        source.Padding = new Thickness(8, 0, 8, 1);
        var time = Kit.Hint(row.Time, wrap: false);
        ToolTipService.SetToolTip(time, row.FullTime);
        time.VerticalAlignment = VerticalAlignment.Center;
        // The stored record is one click away, after the readable line.
        var raw = new HyperlinkButton { Content = row.Facts, Style = Res.Style("QuietLinkStyle"), HorizontalAlignment = HorizontalAlignment.Left };
        AutomationProperties.SetName(raw, $"查看原始数据 {row.Facts}");
        ToolTipService.SetToolTip(raw, "查看原始数据");
        raw.Click += (_, _) =>
        {
            var view = Kit.Column(8, Kit.Strong(row.Kind), Kit.Mono(row.Payload), row.PayloadCut ? Kit.Hint("仅显示前 2000 字。") : null);
            new Flyout { Content = new Border { MaxWidth = 480, MaxHeight = 400, Child = Kit.Scroll(view, new Thickness(0, 0, 12, 0)) } }.ShowAt(raw);
        };
        body.Children.Add(raw);
        var grid = new Grid { ColumnSpacing = 12, Padding = new Thickness(0, 8, 0, 8) };
        for (var i = 0; i < 3; i++)
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = i == 1 ? new GridLength(1, GridUnitType.Star) : GridLength.Auto });
        var right = Kit.Row(8, source, time);
        right.VerticalAlignment = VerticalAlignment.Top;
        Grid.SetColumn(body, 1);
        Grid.SetColumn(right, 2);
        Kit.Fill(grid, icon, body, right);
        return grid;
    }

    UIElement Changes(TaskState t, StageView? s)
    {
        var buttons = Kit.Wrap();
        var read = Kit.Ghost("\uE72C", t.Changes == null ? "读取工作树差异" : "重新读取", () => shell.Ask("taskDiff"));
        read.IsEnabled = t.Running == null;
        buttons.Children.Add(read);
        if (s?.Delivery?.HasDiff == true)
            buttons.Children.Add(Kit.Ghost("\uE7B8", "查看阶段差异", () => shell.Ask("stageDiff", new { stage = s.Id }), "这个阶段交付的文件"));
        var panel = Kit.Column(8, buttons);
        if (t.Changes is not { } changes)
        {
            panel.Children.Add(Kit.Hint(t.Running != null ? "执行结束后会读取改动。" : "正在读取和派工时相比的实际改动…"));
            return panel;
        }
        if (changes.Files.Count == 0) panel.Children.Add(Kit.Hint("没有改动。"));
        foreach (var file in changes.Files.Take(100)) panel.Children.Add(Kit.Mono(file));
        if (changes.Files.Count > 100) panel.Children.Add(Kit.Hint($"另有 {changes.Files.Count - 100} 个文件"));
        if (changes.Diff.Trim().Length > 0) panel.Children.Add(new DiffView(changes.Diff, changes.Truncated));
        return panel;
    }

    UIElement Delivery(StageView s)
    {
        if (s.Delivery is not { } d) return Kit.Hint("这个阶段还没有交付。");
        return Kit.Column(8, Markdown.View(d.Note, shell), Kit.Strong($"{d.Files.Count} 个改动文件"), Kit.Mono(string.Join("\n", d.Files)));
    }

    UIElement Review(TaskState t, StageView s, bool manual)
    {
        var panel = Kit.Column(8);
        if (s.Review is { } r)
        {
            panel.Children.Add(Kit.Wrap(Kit.Pill(r.Passed ? "success" : "danger", r.Passed ? "已通过" : "已退回"), Kit.Hint($"{Who(r.Reviewer)} · 第 {r.Attempt} 轮")));
            panel.Children.Add(Markdown.View(r.Evidence, shell));
        }
        else if (!manual) panel.Children.Add(Kit.Hint("这个阶段还没有验收。"));
        if (!manual || t.Running != null) return panel;

        var key = $"{subject}|{s.Id}";
        var stamp = t.Stamp;
        var reason = new TextBox
        {
            Header = "验收或退回理由", Text = reasons.GetValueOrDefault(key) ?? "", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 80,
            PlaceholderText = "写清核对了什么，或者要改什么",
        };
        var seen = new CheckBox { Content = new TextBlock { Text = $"我已核对“改动文件”里的 {t.Changes?.Files.Count ?? 0} 个文件", TextWrapping = TextWrapping.Wrap } };
        // Each acceptance item this stage is asked about gets a verdict and a reason of its own.
        var items = s.Acceptance ?? [];
        var itemForm = Kit.Column(12);
        string Draft(AcceptanceItemView item) => $"{key}|{item.Key}";
        Action? check = null;
        var itemBoxes = new List<(ComboBox Choice, TextBox Because)>();
        foreach (var item in items)
        {
            var (verdict, written) = itemDrafts.GetValueOrDefault(Draft(item));
            var choice = new ComboBox
            {
                ItemsSource = Verdicts.Select(v => v.Label).ToList(), PlaceholderText = "选择结论", MinWidth = 150,
                SelectedIndex = Array.FindIndex(Verdicts, v => v.Value == verdict),
            };
            AutomationProperties.SetName(choice, $"第 {item.Key} 条的结论");
            AutomationProperties.SetHelpText(choice, item.Text);
            var because = new TextBox { Text = written ?? "", PlaceholderText = "依据：看了什么、怎么判断的", TextWrapping = TextWrapping.Wrap };
            AutomationProperties.SetName(because, $"第 {item.Key} 条的依据");
            AutomationProperties.SetHelpText(because, item.Text);
            void Save()
            {
                var value = choice.SelectedIndex >= 0 ? Verdicts[choice.SelectedIndex].Value : null;
                itemDrafts[Draft(item)] = (value, because.Text);
                check?.Invoke();
            }
            choice.SelectionChanged += (_, _) => Save();
            because.TextChanged += (_, _) => Save();
            itemBoxes.Add((choice, because));
            itemForm.Children.Add(Kit.Column(8, Kit.Strong($"第 {item.Key} 条"), Kit.Selectable(Res.Text(item.Text)), choice, because));
        }
        // When the items hold for the same reason, one press records that for each item not yet decided; an item the person
        // already judged otherwise keeps its verdict and basis, and each can still be changed after.
        var allPassed = Kit.Ghost("\uE73E", "其余各条判为通过，依据用上面的理由", () =>
        {
            var passedAt = Array.FindIndex(Verdicts, v => v.Value == "passed");
            foreach (var (choice, because) in itemBoxes)
            {
                if (choice.SelectedIndex >= 0 && choice.SelectedIndex != passedAt) continue;
                choice.SelectedIndex = passedAt;
                if (because.Text.Trim().Length == 0) because.Text = reason.Text.Trim();
            }
        });
        List<object> ItemVerdicts() => items.Select(item =>
        {
            var (verdict, written) = itemDrafts.GetValueOrDefault(Draft(item));
            return (object)new { key = item.Key, verdict, reason = (written ?? "").Trim() };
        }).ToList();
        Button Decide(string glyph, string text, bool passed) => Kit.Secondary(glyph, text, () =>
            Run(t, items.Count == 0
                ? (object)new { action = "manual", stage = s.Id, reason = reason.Text.Trim(), passed, stamp }
                : new { action = "manual", stage = s.Id, reason = reason.Text.Trim(), passed, stamp, items = ItemVerdicts() }));
        var pass = Decide("\uE73E", "人工通过", true);
        var back = Decide("\uE7A7", "人工退回", false);
        var why = Kit.Hint("");
        void Check()
        {
            // The stamp ties the decision to the content on screen. If that changes, this form starts again unchecked.
            var blocked = t.ReviewBlocked ?? (stamp == null ? "先读取工作树差异。人工验收只对你看过的内容有效。"
                : seen.IsChecked != true ? "先核对改动，再勾选上面一项。"
                : items.Any(Unanswered) ? "每一条验收条件都要选结论、写依据。"
                : reason.Text.Trim().Length == 0 ? "先填写理由。" : null);
            var failedItem = items.Any(item => itemDrafts.GetValueOrDefault(Draft(item)).Verdict == "failed");
            pass.IsEnabled = blocked == null && !failedItem;
            back.IsEnabled = blocked == null;
            why.Text = blocked ?? (failedItem ? "有一条判为未通过，这个阶段只能退回。" : "");
        }
        bool Unanswered(AcceptanceItemView item)
        {
            var (verdict, written) = itemDrafts.GetValueOrDefault(Draft(item));
            return verdict == null || (written ?? "").Trim().Length == 0;
        }
        check = Check;
        reason.TextChanged += (_, _) => { reasons[key] = reason.Text; allPassed.IsEnabled = reason.Text.Trim().Length > 0; Check(); };
        allPassed.IsEnabled = reason.Text.Trim().Length > 0;
        seen.Click += (_, _) => Check();
        seen.IsEnabled = stamp != null;
        Check();
        // The overall reason comes first, so the items can take it as their basis.
        Kit.Fill(panel, seen, reason, items.Count > 0 ? Kit.Column(8, Kit.Strong("逐条验收"), items.Count > 1 ? allPassed : null, itemForm) : null,
            Kit.Wrap(pass, back), why);
        return panel;
    }

    static UIElement Redlines(RedlineView? red) => red?.State switch
    {
        "error" => Kit.Selectable(Kit.Tone("danger", red.Error ?? "核对失败")),
        "checking" => Kit.Hint("正在核对任务证据…"),
        "ready" => Kit.Fill(new StackPanel { Spacing = 12 }, (red.Rows ?? []).Select(row =>
            Kit.Column(4, Kit.Pill(row.Tone, row.Title), row.Detail.Length > 0 ? Kit.Selectable(Kit.Hint(row.Detail)) : null)).ToArray()),
        _ => Kit.Hint("这一步做完后核对红线。"),
    };

    UIElement Tests(TaskState t, StageView s, List<TestView>? tests)
    {
        if (s.RequiredTests.Count == 0) return Kit.Hint("派工时没有设置必需测试。");
        if (t.Running != null) return Kit.Hint("这一步做完后可以查看和运行测试。");
        var panel = Kit.Column(12);
        if (tests == null)
        {
            // The saved evidence is read once when the section opens; reading it is not a decision. A read that did not get
            // through, or that the host ran and ended without results, says so and can be tried again. (Here nothing runs: a
            // read that got through has ended.)
            var asked = $"{subject}|{s.Id}";
            if (testsAsked != asked) { testsAsked = asked; _ = ReadTests(t, s.Id, asked); }
            if (testsFailed == asked || testsSent == asked)
            {
                panel.Children.Add(Kit.Hint("没能读到测试结果。"));
                panel.Children.Add(Kit.Secondary("\uE72C", "重新读取", () => ReadTests(t, s.Id, asked, redraw: true)));
            }
            else panel.Children.Add(Kit.Hint("正在读取测试结果…"));
            foreach (var name in s.RequiredTests) panel.Children.Add(Kit.Mono(name));
            return panel;
        }
        foreach (var test in tests)
        {
            // The status says how it went. An exit code is shown only when it failed, for whoever looks into it.
            var row = Kit.Column(8, Kit.Wrap(Kit.Strong(test.Name), Kit.Pill(test.Tone, test.Status),
                test.ExitCode is { } code and not 0 ? Kit.Hint($"退出码 {code}") : null));
            if (test.Detail.Length > 0) row.Children.Add(Kit.Selectable(Kit.Hint(test.Detail)));
            if (test.Report is { } report)
            {
                // The report goes by its file name. The folder it is in shows on hover.
                var file = Kit.Hint($"报告 {Path.GetFileName(report)}", wrap: false);
                ToolTipService.SetToolTip(file, report);
                row.Children.Add(file);
            }
            // The map check is the program's own: it runs by itself at acceptance and has no command to edit.
            if (test.BuiltIn)
            {
                row.Children.Add(Kit.Hint("这是程序自带的地图核对，验收时会自动运行，不需要填写命令。"));
                panel.Children.Add(row);
                continue;
            }
            if (test.CommandHidden)
            {
                row.Children.Add(Kit.Hint("已保存的命令包含凭据，这里不显示。可以执行原命令，或输入完整的新命令替换。"));
                // What the host keeps hidden is not kept in the window's own file either.
                if (shell.State.Tests.Remove(test.Name)) shell.SaveStateLater();
            }
            row.Children.Add(TestCommand(t, s, test));
            panel.Children.Add(row);
        }
        return panel;
    }

    // The section whose evidence was asked for, one whose read was refused, and one whose read the host took on. The host's
    // changes arrive before its answer, so once the answer is in, the read shows as running until it ends.
    string? testsAsked, testsFailed, testsSent, reviewOpened;

    /// <summary>
    /// Reads a stage's saved test evidence. Opened by the section while it is being built, it draws nothing then; a press of
    /// "重新读取" shows the read at once. The answer is drawn when it comes, outside any build.
    /// </summary>
    async Task<bool> ReadTests(TaskState t, string stage, string asked, bool redraw = false)
    {
        testsFailed = testsSent = null;
        if (redraw) Redraw(t);
        var ok = await Run(t, new { action = "tests", stage });
        // An answer for a section that is no longer the one asked about changes nothing.
        if (testsAsked != asked) return ok;
        if (ok) testsSent = asked;
        else testsFailed = asked;
        Redraw(t);
        return ok;
    }

    void Redraw(TaskState t)
    {
        if (shell.Host.Get<TaskState>("task") is { } now && now.Id == t.Id) ShowTask(now);
    }

    /// <summary>
    /// How a required test runs, as a program, its arguments and a time limit instead of JSON. The program may be named
    /// ("python") and is found on the system path, or given relative to the project; the last command of the same test in this
    /// project fills the form, and for a test never run here the project's files suggest one. Saving runs it at once. A command
    /// the host keeps hidden, because it holds credentials, is never filled in or remembered.
    /// </summary>
    UIElement TestCommand(TaskState t, StageView s, TestView test)
    {
        var (program, args, timeout) = test.CommandHidden ? ("", new List<string>(), 120)
            : SavedCommand(test.Command) ?? Remembered(test.Name) ?? SuggestedCommand(test.Name);
        var programBox = new TextBox { Header = "程序", Text = ProgramName(program), PlaceholderText = "例如 python", MinWidth = 160 };
        var argsBox = new TextBox { Header = "参数", Text = JoinArgs(args), PlaceholderText = "例如 -m pytest -q", MinWidth = 260 };
        var timeoutBox = new NumberBox { Header = "最长秒数", Value = timeout, Minimum = 1, Maximum = 86400, SmallChange = 30, SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Compact, MinWidth = 120 };
        // Each field says which test it belongs to; the program's full path is offered to screen readers and on hover.
        AutomationProperties.SetName(programBox, $"程序（{test.Name}）");
        AutomationProperties.SetName(argsBox, $"参数（{test.Name}）");
        AutomationProperties.SetName(timeoutBox, $"最长秒数（{test.Name}）");
        if (Path.IsPathFullyQualified(program))
        {
            ToolTipService.SetToolTip(programBox, program);
            AutomationProperties.SetHelpText(programBox, program);
        }
        var saveAndRun = Kit.Secondary("\uE768", "保存并执行", async () =>
        {
            var name = programBox.Text.Trim().Trim('"').Trim();
            if (name.Length == 0)
            {
                shell.ShowMessage("请填写程序名，或者程序的完整路径。", error: true);
                return false;
            }
            // A program left as it was keeps the file it was found at, while that file is still there.
            var (exe, problem) = name == ProgramName(program) && Path.IsPathFullyQualified(program) && File.Exists(program)
                ? (program, null) : FindProgram(name, shell.Data?.Repo);
            if (exe == null)
            {
                shell.ShowMessage(problem ?? $"找不到程序“{name}”。请写它的完整路径，或者先把它装好。", error: true);
                return false;
            }
            if (!TrySplitArgs(argsBox.Text, out var argv))
            {
                shell.ShowMessage("参数里有没配对的引号，请检查一下。", error: true);
                return false;
            }
            if (argv.Count > 512 || argv.Any(a => a.Length > 32767 || a.Contains('\0')))
            {
                shell.ShowMessage("参数不能超过 512 个，每个不能太长，也不能含有空字符。", error: true);
                return false;
            }
            var seconds = double.IsNaN(timeoutBox.Value) ? 120 : (int)Math.Clamp(timeoutBox.Value, 1, 86400);
            var command = new { program = exe, args = argv, timeout_seconds = seconds };
            // Saved and run as one operation: a run asked for separately would meet the save still in progress.
            if (!await Run(t, new { action = "configureTest", stage = s.Id, name = test.Name, command, run = true })) return false;
            // Remembered for the next task only when the host would show it: a command it would hide for its credentials is not
            // kept, and an earlier one of the same test is let go.
            if (!LooksSecret(exe, argv, seconds)) shell.State.Tests[test.Name] = new SavedTest(exe, argv, seconds);
            else shell.State.Tests.Remove(test.Name);
            shell.SaveStateLater();
            return true;
        });
        var run = Kit.Secondary("\uE72C", "再执行一次", () => Run(t, new { action = "runTest", stage = s.Id, name = test.Name }));
        run.Visibility = test.HasCommand ? Visibility.Visible : Visibility.Collapsed;
        var fields = new WrapPanel { HorizontalSpacing = 12, VerticalSpacing = 8 };
        Kit.Fill(fields, programBox, argsBox, timeoutBox);
        return Kit.Column(8, fields, Kit.Wrap(saveAndRun, run));
    }

    static (string Program, List<string> Args, int Timeout)? SavedCommand(string? json)
    {
        if (string.IsNullOrWhiteSpace(json)) return null;
        try
        {
            using var doc = System.Text.Json.JsonDocument.Parse(json);
            var root = doc.RootElement;
            var args = root.TryGetProperty("args", out var a) ? a.EnumerateArray().Select(x => x.GetString() ?? "").ToList() : [];
            var timeout = root.TryGetProperty("timeout_seconds", out var s) && s.TryGetInt32(out var n) ? n : 120;
            return (root.GetProperty("program").GetString() ?? "", args, timeout);
        }
        catch (Exception e) when (e is System.Text.Json.JsonException or KeyNotFoundException or InvalidOperationException) { return null; }
    }

    (string, List<string>, int)? Remembered(string name) =>
        shell.State.Tests.TryGetValue(name, out var saved) ? (saved.Program, saved.Args, saved.Timeout) : null;

    /// <summary>The host's own credential markers (archmap-infra redact.rs), so the window keeps exactly what the host would show.</summary>
    static readonly System.Text.RegularExpressions.Regex Secretish = new("""
        (?:authorization|proxy[-_]authorization|set-cookie|cookie|(?:[\w.-]+[-_])?(?:api[-_]?key|access[-_]?token|refresh[-_]?token|auth[-_]?token|password|passwd|secret|client[-_]?secret)|token)
        (?:[\s"'\\]*[:=]|\s+(?:bearer|basic)\s+) |
        (?:^|[\s"'])--?(?:[\w.-]+[-_])?(?:api[-_]?key|access[-_]?token|refresh[-_]?token|token|password|passwd|secret)\b |
        \b(?:bearer|basic)\s+[a-z0-9+/=_-]{12,} |
        \b(?:sk-(?:ant-)?|gh[pousr]_|github_pat_|xox[baprs]-)[a-z0-9_-]{15,} |
        \beyJ[a-z0-9_-]{8,}\.[a-z0-9_-]+\.[a-z0-9_-]+ |
        ://[^/\s]+:[^/@\s]+@
        """, System.Text.RegularExpressions.RegexOptions.IgnoreCase | System.Text.RegularExpressions.RegexOptions.IgnorePatternWhitespace
        // Without backtracking, like the host's engine, so a long argument cannot hold up the window.
        | System.Text.RegularExpressions.RegexOptions.NonBacktracking);

    /// <summary>Whether the host would hide this command: its markers, matched on the command as the host stores it.</summary>
    static bool LooksSecret(string program, List<string> args, int seconds)
    {
        var stored = System.Text.Json.JsonSerializer.Serialize(new { program, args, timeout_seconds = seconds },
            new System.Text.Json.JsonSerializerOptions { Encoder = System.Text.Encodings.Web.JavaScriptEncoder.UnsafeRelaxedJsonEscaping });
        return Secretish.IsMatch(stored) || stored.Contains("PRIVATE KEY-----");
    }

    /// <summary>
    /// What the project's own files suggest: cargo test for Rust; for Python a check script named like the test runs as a script
    /// when it is one, and through pytest otherwise, so a file of test functions is never run without its tests.
    /// </summary>
    (string, List<string>, int) SuggestedCommand(string name)
    {
        var repo = shell.Data?.Repo;
        if (string.IsNullOrEmpty(repo) || !Directory.Exists(repo)) return ("", [], 120);
        if (File.Exists(Path.Combine(repo, "Cargo.toml"))) return ("cargo", ["test", "-q"], 1800);
        var tests = Path.Combine(repo, "tests");
        if (Directory.Exists(tests))
        {
            var key = name.Replace('-', '_').ToLowerInvariant();
            foreach (var file in PythonFiles(tests))
            {
                if (!Path.GetFileNameWithoutExtension(file).ToLowerInvariant().Contains(key)) continue;
                var rel = Path.GetRelativePath(repo, file).Replace('\\', '/');
                var script = false;
                try { script = File.ReadAllText(file).Contains("__main__"); }
                catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
                return script ? ("python", ["-B", rel], 120) : ("python", ["-m", "pytest", "-q", rel], 600);
            }
        }
        // A tests folder suggests pytest only when there is Python in it.
        if (File.Exists(Path.Combine(repo, "pyproject.toml")) || File.Exists(Path.Combine(repo, "pytest.ini"))
            || Directory.Exists(tests) && PythonFiles(tests).Any())
            return ("python", ["-m", "pytest", "-q"], 600);
        return ("", [], 120);
    }

    /// <summary>Python files in the tests folder and the folders right under it; a folder that cannot be read is skipped.</summary>
    static IEnumerable<string> PythonFiles(string tests)
    {
        IEnumerable<string> Read(Func<IEnumerable<string>> list)
        {
            try { return list().ToList(); }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException) { return []; }
        }
        foreach (var file in Read(() => Directory.EnumerateFiles(tests, "*.py"))) yield return file;
        foreach (var dir in Read(() => Directory.EnumerateDirectories(tests)))
            foreach (var file in Read(() => Directory.EnumerateFiles(dir, "*.py"))) yield return file;
    }

    static string ProgramName(string program) => Path.IsPathFullyQualified(program) ? Path.GetFileNameWithoutExtension(program) : program;

    /// <summary>
    /// A program the host can run: a full path, a path inside the project, or a name found on the system path. The host runs
    /// only .exe files, so a .cmd or .bat script is refused with what to write instead.
    /// </summary>
    static (string? Path, string? Problem) FindProgram(string name, string? repo)
    {
        const string script = "测试只能直接运行 .exe 程序。像 npm 这样的 .cmd 脚本，请把程序写成 node，参数写它要运行的脚本。";
        static bool Exe(string path) => path.EndsWith(".exe", StringComparison.OrdinalIgnoreCase);
        if (name.EndsWith(".cmd", StringComparison.OrdinalIgnoreCase) || name.EndsWith(".bat", StringComparison.OrdinalIgnoreCase)
            || name.EndsWith(".ps1", StringComparison.OrdinalIgnoreCase))
            return (null, script);
        if (Path.IsPathFullyQualified(name))
        {
            // Like a name, a full path may leave out .exe.
            if (File.Exists(name)) return Exe(name) ? (name, null) : (null, script);
            return !Exe(name) && File.Exists(name + ".exe") ? (name + ".exe", null) : (null, null);
        }
        if (name.Contains('\\') || name.Contains('/'))
        {
            // A path inside the project, such as .venv\\Scripts\\python.exe; never one that climbs out of it.
            if (string.IsNullOrEmpty(repo)) return (null, null);
            var root = Path.GetFullPath(repo).TrimEnd('\\') + '\\';
            var full = Path.GetFullPath(Path.Combine(repo, name));
            if (!full.StartsWith(root, StringComparison.OrdinalIgnoreCase)) return (null, "程序的路径要在项目文件夹里面，或者写完整路径。");
            var candidate = Exe(full) ? full : full + ".exe";
            return File.Exists(candidate) ? (candidate, null) : (null, null);
        }
        var file = Exe(name) ? name : name + ".exe";
        var folders = (Environment.GetEnvironmentVariable("PATH") ?? "").Split(Path.PathSeparator)
            .Select(dir => dir.Trim().Trim('"').Trim()).Where(Path.IsPathFullyQualified).ToList();
        foreach (var folder in folders)
        {
            try
            {
                var candidate = Path.Combine(folder, file);
                if (File.Exists(candidate)) return (candidate, null);
            }
            catch (ArgumentException) { }
        }
        // A name that is a script on the path (npm is npm.cmd) gets the advice for scripts, not "not found".
        if (!Exe(name))
            foreach (var folder in folders)
                foreach (var ext in new[] { ".cmd", ".bat", ".ps1" })
                {
                    try { if (File.Exists(Path.Combine(folder, name + ext))) return (null, script); }
                    catch (ArgumentException) { }
                }
        return (null, null);
    }

    /// <summary>Joins arguments the way Windows splits them again (CommandLineToArgvW), so what is saved is what is shown.</summary>
    static string JoinArgs(IEnumerable<string> args) => string.Join(" ", args.Select(Quote));

    static string Quote(string arg)
    {
        if (arg.Length > 0 && !arg.Any(c => char.IsWhiteSpace(c) || c == '"')) return arg;
        var text = new System.Text.StringBuilder("\"");
        var slashes = 0;
        foreach (var c in arg)
        {
            if (c == '\\') { slashes++; continue; }
            // Backslashes before a quote are doubled and the quote escaped; elsewhere they stand as they are.
            text.Append('\\', c == '"' ? slashes * 2 + 1 : slashes);
            slashes = 0;
            text.Append(c);
        }
        // Backslashes before the closing quote are doubled so it still closes.
        return text.Append('\\', slashes * 2).Append('"').ToString();
    }

    /// <summary>Splits arguments as Windows does: quotes group, and 2n backslashes before a quote are n backslashes and the quote
    /// closes, 2n+1 are n and a literal quote. An unclosed quote is refused rather than swallowing the rest.</summary>
    static bool TrySplitArgs(string text, out List<string> args)
    {
        args = [];
        var current = new System.Text.StringBuilder();
        bool quoted = false, any = false;
        for (var i = 0; i < text.Length; i++)
        {
            var c = text[i];
            if (c == '\\')
            {
                var n = 0;
                while (i < text.Length && text[i] == '\\') { n++; i++; }
                if (i < text.Length && text[i] == '"')
                {
                    current.Append('\\', n / 2);
                    if (n % 2 == 1) current.Append('"');
                    else quoted = !quoted;
                }
                else { current.Append('\\', n); i--; }
                any = true;
            }
            else if (c == '"') { quoted = !quoted; any = true; }
            else if (char.IsWhiteSpace(c) && !quoted) { if (any) { args.Add(current.ToString()); current.Clear(); any = false; } }
            else { current.Append(c); any = true; }
        }
        if (quoted) return false;
        if (any) args.Add(current.ToString());
        return true;
    }

    UIElement Frozen(TaskState t, StageView s)
    {
        var grid = new Grid { ColumnSpacing = 16, RowSpacing = 8 };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        void Add(string name, FrameworkElement value)
        {
            var row = grid.RowDefinitions.Count;
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            var label = Kit.Hint(name);
            Grid.SetRow(label, row);
            Grid.SetRow(value, row);
            Grid.SetColumn(value, 1);
            Kit.Fill(grid, label, value);
        }
        var review = s.ReviewProvider is null or "" ? "" : s.ReviewProvider is "manual" or "human" or "user" ? "人工验收"
            : $"{Kit.Provider(s.ReviewProvider)} · {s.ReviewModel} · {(s.ReviewEffort is { Length: > 0 } e ? e : "默认强度")}";
        Add("角色", Res.Text(s.Role));
        Add("实施", Res.Text($"{Kit.Provider(s.Provider)} · {s.Model} · {(s.Effort.Length > 0 ? s.Effort : "默认强度")}"));
        Add("验收", Res.Text(string.Join(" · ", new[] { Who(s.Reviewer), review }.Where(x => x.Length > 0))));
        Add("步骤", Kit.Mono(string.Join("、", s.Steps)));
        if (s.DependsOn.Count > 0) Add("先交付", Res.Text(string.Join("、", s.DependsOn.Select(id => t.Stages?.FirstOrDefault(x => x.Id == id)?.Role ?? id))));
        Add("允许文件", Kit.Mono(string.Join("\n", s.Files)));
        return Kit.Column(12, Kit.Hint("派工时冻结，执行中不会变化。"), grid, Kit.Ghost("\uE8A5", "查看冻结提示词与参数", () => _ = InfoAsync(s.Id)));
    }

    // ------------------------------------------------------------------ merge

    UIElement Merge(TaskState t, MergeView m)
    {
        // Starts from what the task is called, so the usual merge needs no typing; the person can still rewrite it.
        var message = new TextBox
        {
            Header = m.External != null && m.Files.Count == 0 ? "更新说明" : "提交说明", Text = t.Title ?? "", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 64,
        };
        // What the press will do, in its own words: a map kept outside the code is written only by a press that says so, with its
        // diff right above.
        var (title, verb) = (m.External != null, m.Files.Count > 0) switch
        {
            (true, false) => ("应用地图更新", "应用已确认的地图更新"),
            (true, true) => ("提交合入，并更新外置地图", "提交合入，并更新外置地图"),
            _ => ("提交并快进合入", "确认提交并快进合入"),
        };
        var confirm = Kit.Primary("\uE73E", verb, () =>
            Run(t, new { action = "merge", snapshot = m.Snapshot, message = message.Text.Trim(), external = m.External != null }));
        var why = Kit.Hint("");
        void Check()
        {
            var blocked = message.Text.Trim().Length == 0 ? "先填写说明。" : null;
            confirm.IsEnabled = blocked == null;
            why.Text = blocked ?? "";
        }
        message.TextChanged += (_, _) => Check();
        Check();
        why.VerticalAlignment = VerticalAlignment.Center;
        var panel = Kit.Column(12, Kit.Strong(title),
            // A map-only update writes no branch, so it names none.
            m.Files.Count > 0 || m.External == null
                ? Kit.Wrap(Kit.Pill("accent", $"目标分支 {m.Target}"), Kit.Hint($"第 {m.Attempt} 轮"), Kit.Hint("只合入已经验收的内容"))
                : Kit.Wrap(Kit.Hint($"第 {m.Attempt} 轮"), Kit.Hint("只应用已经确认的地图更新")),
            m.Files.Count > 0 ? Kit.Disclosure($"{m.Files.Count} 个变动文件", () => Kit.Mono(string.Join("\n", m.Files))) : null);
        if (m.External is { } external)
        {
            panel.Children.Add(Kit.Inset(Kit.Column(8, Kit.Strong(m.Files.Count > 0 ? "外置地图会一起更新" : "外置地图"), Kit.Mono(external.Target),
                Kit.Hint("原件会先备份到任务目录。"),
                Kit.Disclosure("查看地图差异", () => new DiffView(external.Diff, external.Truncated)))));
        }
        Kit.Fill(panel, message, Kit.Wrap(confirm, Kit.Secondary(null, m.Files.Count > 0 ? "取消合入" : "取消", () => shell.Ask("cancelMerge")), why));
        return Kit.Card(panel);
    }

    // ------------------------------------------------------------------ revert

    /// <summary>A merge that reached its branch and has not been undone can be undone once.</summary>
    static bool Revertable(TaskState t) =>
        t.CanPrepareRevert && t.Revert == null;

    /// <summary>
    /// Undoing a merge is said the same way as every step that cannot be taken back by accident: what will happen, which files,
    /// whether it can be undone again, and a button that names the action.
    /// </summary>
    UIElement Revert(TaskState t, RevertView r)
    {
        var files = r.Files ?? [];
        var conflicts = r.Conflicts ?? [];
        if (!r.Ready)
        {
            // What stops it comes first; what undoing would do is not worth reading until it can be done.
            var stopped = Kit.Column(12, Kit.Strong("撤回这次合入"), new InfoBar
            {
                IsOpen = true, IsClosable = false, Severity = InfoBarSeverity.Error, Title = "现在不能撤回", Message = r.Why ?? "",
            });
            foreach (var conflict in conflicts)
            {
                var lines = Kit.Column(4, Kit.Mono(conflict.File ?? ""));
                foreach (var commit in conflict.Commits ?? []) lines.Children.Add(Kit.Hint($"{commit.When}　{commit.Subject}"));
                stopped.Children.Add(Kit.Inset(lines));
            }
            if (conflicts.Count > 0) stopped.Children.Add(Kit.Hint("这些文件在合入之后又被改过。先处理好这些改动，再来撤回。"));
            stopped.Children.Add(Kit.Secondary(null, "关闭", () => Run(t, new { action = "cancelRevert" })));
            return Kit.Card(stopped);
        }
        var panel = Kit.Column(12, Kit.Strong("撤回这次合入"),
            Kit.Wrap(Kit.Pill("warn", "会改动目标分支"), Kit.Hint($"目标分支 {r.Target}")),
            Res.Text(files.Count > 0
                ? "会在目标分支上加一个还原提交，把下面这些文件恢复到合入之前。工作区里没有提交的改动不会被碰。"
                : "会把这次合入恢复到合入之前。工作区里没有提交的改动不会被碰。"));
        if (files.Count > 0) panel.Children.Add(Kit.Disclosure($"{files.Count} 个文件会恢复", () => Kit.Mono(string.Join("\n", files))));
        if (r.External) panel.Children.Add(Kit.Hint("外置地图也会恢复到合入之前的那一版，现在的文件会先另存一份。"));
        if (r.Message is { Length: > 0 } said) panel.Children.Add(Kit.Wrap(Kit.Hint("还原提交会写："), Kit.Selectable(Kit.Strong(said))));
        panel.Children.Add(Kit.Hint("还原提交是一个普通提交。以后需要时，可以用 Git 把它再还原回来。"));
        // The commit was prepared with the form; what the person writes here is why, kept in the task log.
        var message = new TextBox { Header = "撤回的原因（记进任务日志）", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 48, PlaceholderText = "例如：上线后发现退款页显示错了" };
        AutomationProperties.SetName(message, "撤回的原因");
        var confirm = Kit.Primary("\uE7A7", "确认撤回这次合入", async () =>
        {
            var ok = await Run(t, new { action = "revert", form = r.Form, message = message.Text.Trim() });
            if (ok) Kit.Announce(this, "已撤回这次合入");
            return ok;
        });
        var why = Kit.Hint("");
        why.VerticalAlignment = VerticalAlignment.Center;
        void Check()
        {
            confirm.IsEnabled = message.Text.Trim().Length > 0;
            why.Text = confirm.IsEnabled ? "" : "先写撤回的原因。";
        }
        message.TextChanged += (_, _) => Check();
        Check();
        Kit.Fill(panel, message, Kit.Wrap(confirm, Kit.Secondary(null, "取消", () => Run(t, new { action = "cancelRevert" })), why));
        return Kit.Card(panel);
    }

    /// <summary>One short line; every count is on its tooltip and read with it.</summary>
    static UIElement Usage(UsageView usage)
    {
        var text = Kit.Hint($"用量：{usage.Line}");
        var line = Kit.Wrap(Kit.QuietIcon("\uE9D9"), text);
        foreach (var child in line.Children.OfType<FrameworkElement>()) child.VerticalAlignment = VerticalAlignment.Center;
        if (usage.Line != usage.Text)
        {
            ToolTipService.SetToolTip(line, usage.Text);
            AutomationProperties.SetHelpText(text, usage.Text);
        }
        return line;
    }

    // ------------------------------------------------------------------ dialogs

    async Task RetryAsync(TaskState t)
    {
        var key = $"{subject}|retry";
        var reason = new TextBox
        {
            Header = "为什么要新开一轮", Text = reasons.GetValueOrDefault(key) ?? "", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 96,
            PlaceholderText = "写清哪里要改。这段话会交给下一轮的 Agent。",
        };
        // The boxes start at the limits this round had, so a person sees them before changing them.
        var current = Stage(t)?.Limits;
        var (actions, minutes) = LimitBoxes((int?)current?.Actions, (int?)current?.Minutes);
        var before = ReadLimits(actions, minutes);
        var dialog = new ContentDialog
        {
            Title = "退回并新开一轮", PrimaryButtonText = "新开一轮", CloseButtonText = "取消", DefaultButton = ContentDialogButton.Close,
            IsPrimaryButtonEnabled = reason.Text.Trim().Length > 0,
            Content = Kit.Column(12, Res.Text("工作树和已有改动会保留。上一轮的交付和验收只作为记录，要重新交付和验收。"), reason,
                Kit.Hint("新一轮的上限：不动就沿用，改了就按新的算，清空就是不限。"), Kit.Row(12, actions, minutes)),
        };
        reason.TextChanged += (_, _) => { reasons[key] = reason.Text; dialog.IsPrimaryButtonEnabled = reason.Text.Trim().Length > 0; };
        if (await shell.ShowDialog(dialog) != ContentDialogResult.Primary) return;
        var after = ReadLimits(actions, minutes);
        // Unchanged limits are left out, so the round keeps what it had. Changed ones replace both; two empty boxes clear them.
        if (after == before) await Run(t, new { action = "retry", reason = reason.Text.Trim() });
        else await Run(t, new { action = "retry", reason = reason.Text.Trim(), limits = LimitsBody(after) });
    }

    /// <summary>The two limits a run can have. Empty means none.</summary>
    internal static (NumberBox Actions, NumberBox Minutes) LimitBoxes(int? actions = null, int? minutes = null)
    {
        NumberBox Box(string header, int? value)
        {
            var box = new NumberBox
            {
                Header = header, PlaceholderText = "不限", Minimum = 1, Maximum = 100000, SmallChange = 5, LargeChange = 50, Width = 160,
                SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Compact, Value = value ?? double.NaN,
            };
            AutomationProperties.SetName(box, header);
            AutomationProperties.SetHelpText(box, "留空表示不限");
            return box;
        }
        return (Box("最多动作数", actions), Box("最多分钟数", minutes));
    }

    /// <summary>What the two boxes say. Empty, or less than one, is no limit.</summary>
    internal static (int? Actions, int? Minutes) ReadLimits(NumberBox actions, NumberBox minutes)
    {
        static int? Read(NumberBox box) => double.IsNaN(box.Value) || box.Value < 1 ? null : (int)Math.Round(box.Value);
        return (Read(actions), Read(minutes));
    }

    /// <summary>The limits as the host takes them: a missing number is no limit, both missing clears them.</summary>
    internal static object LimitsBody((int? Actions, int? Minutes) limits) => new { actions = limits.Actions, minutes = limits.Minutes };

    async Task HandoffAsync(TaskState t)
    {
        if (Stage(t) is not { } s) return;
        string[] agents = ["codex", "claude", "gemini"], efforts = ["", "low", "medium", "high", "xhigh"];
        var agent = new ComboBox { Header = "接力 Agent", ItemsSource = agents.Select(Kit.Provider).ToList(), SelectedIndex = Math.Max(0, Array.IndexOf(agents, s.Provider)), HorizontalAlignment = HorizontalAlignment.Stretch };
        var model = new TextBox { Header = "接力模型", Text = s.Model };
        var effort = new ComboBox
        {
            Header = "推理强度", ItemsSource = efforts.Select(e => e.Length > 0 ? e : "模型默认").ToList(),
            SelectedIndex = Math.Max(0, Array.IndexOf(efforts, s.Effort)), HorizontalAlignment = HorizontalAlignment.Stretch,
        };
        var reason = new TextBox { Header = "交接原因", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 80 };
        var dialog = new ContentDialog
        {
            Title = $"阶段接力 · {s.Role}", PrimaryButtonText = "确认接力", CloseButtonText = "取消", DefaultButton = ContentDialogButton.Close, IsPrimaryButtonEnabled = false,
            Content = Kit.Scroll(Kit.Column(12, Res.Text("把这个阶段交给另一个 Agent 继续。原因和交接内容会写入任务记录，验收方式不变。"), agent, model, effort, reason)),
        };
        void Check() => dialog.IsPrimaryButtonEnabled = model.Text.Trim().Length > 0 && reason.Text.Trim().Length > 0;
        model.TextChanged += (_, _) => Check();
        reason.TextChanged += (_, _) => Check();
        // A new agent needs its own model name. Keeping the old one would send it to the wrong client.
        agent.SelectionChanged += (_, _) => { if (agents[agent.SelectedIndex] != s.Provider && model.Text == s.Model) model.Text = ""; };
        if (await shell.ShowDialog(dialog) == ContentDialogResult.Primary)
            await Run(t, new
            {
                action = "handoff", stage = s.Id, agent = agents[agent.SelectedIndex], model = model.Text.Trim(),
                effort = efforts[effort.SelectedIndex], reason = reason.Text.Trim(),
            });
    }

    async Task BoardAsync(TaskState t)
    {
        var system = new TextBox { Header = "台账名称" };
        var reference = new TextBox { Header = "任务编号或链接" };
        var raw = new TextBox { Header = "或者粘贴引用 JSON", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 80 };
        var dialog = new ContentDialog
        {
            Title = "外部台账引用", PrimaryButtonText = "保存引用", SecondaryButtonText = "导入 JSON", CloseButtonText = "取消",
            IsPrimaryButtonEnabled = false, IsSecondaryButtonEnabled = false,
            Content = Kit.Scroll(Kit.Column(12, Res.Text("只在本机保存引用，不会联网同步。验收结论始终以 ArchMap 的记录为准。"), system, reference, raw)),
        };
        void Check()
        {
            dialog.IsPrimaryButtonEnabled = system.Text.Trim().Length > 0 && reference.Text.Trim().Length > 0;
            dialog.IsSecondaryButtonEnabled = raw.Text.Trim().Length > 0;
        }
        foreach (var box in new[] { system, reference, raw }) box.TextChanged += (_, _) => Check();
        switch (await shell.ShowDialog(dialog))
        {
            case ContentDialogResult.Primary: await Run(t, new { action = "link", system = system.Text.Trim(), reference = reference.Text.Trim() }); break;
            case ContentDialogResult.Secondary: await Run(t, new { action = "importLinks", raw = raw.Text }); break;
        }
    }

    async Task InfoAsync(string? stage)
    {
        if (!await shell.Ask("taskInfo", new { stage })) return;
        infoText = Kit.Mono("");
        UpdateInfo();
        var shown = infoText;
        await shell.ShowDialog(new ContentDialog
        {
            Title = shell.Host.Get<TaskInfoState>("taskInfo")?.Title ?? "任务记录", PrimaryButtonText = "复制", CloseButtonText = "关闭", DefaultButton = ContentDialogButton.Close,
            Content = new Border { MaxHeight = 560, Child = Kit.Scroll(shown, new Thickness(0, 0, 12, 0)) },
        }.OnPrimary(() => shell.CopyText(shown.Text, "已复制所示内容")));
        infoText = null;
        await shell.Ask("closeTaskInfo");
    }

    void UpdateInfo()
    {
        if (infoText == null) return;
        var info = shell.Host.Get<TaskInfoState>("taskInfo");
        infoText.Text = info == null ? "" : info.Busy ? "正在读取…" : info.Text;
    }

    ActivityPanel? activity;

    async Task ActivityAsync()
    {
        if (!await shell.Ask("openActivity", new { task = true })) return;
        activity = new ActivityPanel(shell);
        activity.Refresh();
        await shell.ShowDialog(new ContentDialog
        {
            Title = "任务提问、地图提案与函数归类", CloseButtonText = "关闭",
            Content = new Border { Width = 480, Child = Kit.Scroll(activity, new Thickness(0, 0, 12, 0)) },
        });
        activity = null;
        await shell.Ask("closeActivity");
    }

    public void RefreshActivity() => activity?.Refresh();
}
