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
        var refresh = Kit.IconButton("\uE72C", "", () => _ = shell.Ask("refreshTasks"));
        var headTitle = Res.Text("", "AppSubtitleTextBlockStyle");
        var head = Kit.Split(Kit.Column(0, headTitle, listHint), refresh);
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
        Tr.Keep(() =>
        {
            Kit.Name(refresh, Tr.T("tasks-read-tasks-again"));
            headTitle.Text = Tr.T("nav-tasks");
            AutomationProperties.SetName(stages, Tr.T("tasks-phases"));
        });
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
        if (!shell.Host.Connected || shell.Data is not { } map || shell.Host.Get<ProjectState>("project") is not { } project
            || !MainWindow.SamePath(project.Map, map.MapPath) || !MainWindow.SamePath(project.Repo, map.Repo)) return;
        if (!await shell.Ask("refreshTasks") || narrow || shell.Data != map || shell.Host.Get<TaskState>("task") != null) return;
        if (shell.Host.Get<TasksState>("tasks")?.Cards?.FirstOrDefault(c => c.Group is "running" or "waiting") is { } first)
            await shell.Ask("openTask", new { id = first.Id });
    }

    public bool ToggleTag(int index) => detailHost.Visibility == Visibility.Visible && tags.Toggle(index);

    /// <summary>Who reviews, in words: an agent by its name, a role by its name, and the user as "你".</summary>
    string Who(string? id) => id switch
    {
        null or "" => "",
        "human" or "manual" or "user" => Tr.T("tasks-you"),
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
            none.Child = has ? Kit.Empty("\uE7C1", Tr.T("tasks-pick-task"), Tr.T("tasks-task-s-progress-its"))
                : Kit.Empty("\uE7C1", Tr.T("tasks-no-tasks-yet"), Tr.T("tasks-in-do-list-tick"),
                    Kit.Secondary("\uE9D5", Tr.T("tasks-open-do-list"), () => shell.GoTo("todo")));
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
        listHint.Text = state?.Error is { } error ? Tr.T("tasks-couldn-t-read-tasks", ("error", error)) : list.Count == 0 ? Tr.T("tasks-project-has-no-tasks") : Tr.T("tasks-text", ("count", list.Count));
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
                var t = Kit.Strong(Tr.T("tasks-waiting-for-you", ("count", waiting.Count)));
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
                var name = group switch { "running" => Tr.T("tasks-in-progress"), "waiting" => Tr.T("tasks-waiting-for-you-2"), "closed" => Tr.T("tasks-finished"), _ => Tr.T("tasks-older-task") };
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
        var state = card.Phase is { } phase ? Kit.StatusPill(card.Tone, phase) : Kit.Pill("neutral", Tr.T("tasks-record-only"));


        // A task goes by what it is about. Its id only tells programs apart, so it is the automation id and not on the page.
        var name = card.Title is { Length: > 0 } title ? Kit.Strong(title, wrap: false) : Kit.Mono(card.Id, wrap: false);
        name.TextTrimming = TextTrimming.CharacterEllipsis;
        name.IsTextSelectionEnabled = false;
        TextBlock? origin = null;
        if (card.Requirements is { Count: > 0 } wanted)
        {
            origin = Kit.Hint(Tr.T("tasks-requirement", ("goal", wanted[0].Goal), ("wanted", (wanted.Count > 1 ? Tr.T("tasks-text-19", ("count", wanted.Count)) : ""))), wrap: false);
            origin.TextTrimming = TextTrimming.CharacterEllipsis;
        }
        // The card's content sits on its own border, which is what lights up when the task's state changes.
        var content = new Border
        {
            CornerRadius = new CornerRadius(4), Padding = new Thickness(4, 2, 4, 2), Margin = new Thickness(-4, -2, -4, -2),
            Child = Kit.Column(4, name, origin, Kit.Wrap(state, card.Attempt is { } n ? Kit.Hint(Tr.T("tasks-round", ("n", n))) : null),
                waits != null ? Kit.Tone(waits.Tone, more > 0 ? Tr.T("tasks-text-2", ("title", waits.Title), ("more", more)) : waits.Title) : null),
        };
        var button = new ToggleButton
        {
            Content = content, IsChecked = selected, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch,
            Padding = new Thickness(12), CornerRadius = new CornerRadius(8),
        };
        AutomationProperties.SetName(button, Tr.T("tasks-text-3", ("id", card.Title ?? card.Id), ("card", card.Phase ?? Tr.T("tasks-older-task")), ("origin", (origin != null ? " " + origin.Text : "")))
            + (waits != null ? Tr.T("tasks-waiting-for-you-3", ("title", waits.Title)) + (more > 0 ? Tr.T("tasks-text-4", ("more", more)) : "") : ""));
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
                t.Revert != null, t.CanPrepareRevert, t.Phase, HasReport(t), OutsideScope(t)), () => Now(t, stage)),
        };
        if (t.Requirements is { Count: > 0 } origins)
            rows.Insert(1, ("origin", KeyedStack.Version(t.Id, origins.Select(o => KeyedStack.Version(o.Goal, o.Version, o.Items))), () => Origin(origins)));
        if (!HasReport(t) && t.TrialGoal is { Length: > 0 } goal)
            rows.Insert(1, ("goal", KeyedStack.Version(t.Id, t.Attempt, goal, t.Path, t.Base), () => TrialStart(t, goal)));
        if (HasReport(t))
            rows.Insert(1, ("acceptance", KeyedStack.Version(t.Id, t.Attempt, t.Stamp, t.Merged, t.Running?.Id, t.Redlines,
                t.Changes?.Files, t.TrialGoal, t.Stages!.Select(s => s.Delivery?.Note),
                shell.Data?.Features?.Revision), () => TrialReport(t)));
        // What the task has cost so far. Not in the "now" card, which a screen reader follows, so a running count is not read out.
        if (t.Usage is { Text.Length: > 0 } usage) rows.Add(("usage", usage.Line + "|" + usage.Text, () => Usage(usage)));
        if (t.Merge is { } merge) rows.Add(("merge", KeyedStack.Version(t.Id, t.Attempt, merge), () => Merge(t, merge)));
        if (t.Revert is { } revert) rows.Insert(1, ("revert", KeyedStack.Version(t.Id, t.Attempt, revert), () => Revert(t, revert)));
        top.Show(rows);
        ShowStages(t, stage);
        ShowLog(t);
        // A running task's activity is open too, so each action can be followed as it happens.
        tags.Show(now, stage == null ? LegacyTags(t) : Tags(t, stage), t.Running != null ? "log" : null,
            startCollapsed: t.TrialGoal != null);
        // Keep the scope verdict visible. The manual review button opens its form
        // on demand instead of scrolling past a potential block on entry.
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
        if (narrow) title.Children.Add(Kit.IconButton("\uE72B", Tr.T("tasks-back-task-list"), () => { backToList = true; Refresh(); }));
        // The heading says what the task is about. Where its files are is an action in the menu, not a line to read.
        var id = Res.Text(t.Title is { Length: > 0 } ? t.Title : t.Id, "AppSubtitleTextBlockStyle", wrap: false);
        id.TextTrimming = TextTrimming.CharacterEllipsis;
        Kit.Fill(title, id, Kit.StatusPill(t.Tone, t.Phase ?? Tr.T("tasks-older-task")), t.Attempt > 0 ? Kit.Hint(Tr.T("tasks-round-2", ("attempt", t.Attempt))) : null);
        foreach (var child in title.Children.OfType<FrameworkElement>()) child.VerticalAlignment = VerticalAlignment.Center;

        var code = Kit.IconButton("\uE943", Tr.T("tasks-open-task-worktree-in"), () => _ = shell.Ask("openEditor"));
        var folder = Kit.IconButton("\uE838", Tr.T("tasks-open-in-file-explorer"), () =>
        {
            if (!Directory.Exists(t.Path)) { shell.ShowMessage(Tr.T("tasks-worktree-folder-no-longer"), error: true); return; }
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
        Add("\uE8C8", Tr.T("tasks-copy-worktree-path"), () => shell.CopyText(t.Path, Tr.T("tasks-worktree-path-copied")));
        Add("\uE9D5", Tr.T("tasks-task-questions-map-proposals"), () => _ = ActivityAsync());
        if (!t.Legacy)
        {
            Add("\uE8AB", Tr.T("tasks-hand-over-phase"), () => _ = HandoffAsync(t), idle && !t.Receipt && !t.Merged);
            Add("\uE7A7", Tr.T("tasks-send-back-start-new"), () => _ = RetryAsync(t), idle && !t.Merged);
            menu.Items.Add(new MenuFlyoutSeparator());
            Add("\uE8C8", Tr.T("tasks-copy-task-summary"), () => Run(t, new { action = "export" }), idle);
            Add("\uE71B", Tr.T("tasks-external-tracker-reference"), () => _ = BoardAsync(t), idle);
        }
        else Add("\uE81C", Tr.T("tasks-past-task-records"), () => _ = InfoAsync(null));
        var more = Kit.IconButton("\uE712", Tr.T("tasks-more-task-actions"), () => { });
        more.Flyout = menu;
        return Kit.Split(title, Kit.Row(0, code, folder, more));
    }

    /// <summary>The requirement this task was sent out for, which version of it, and what part of it this task does.</summary>
    /// <remarks>The requirement is quoted: body size, regular weight and the secondary colour, so the task's own name leads.</remarks>
    static StackPanel Origin(List<TaskRequirement> origins) => Kit.Column(12, origins.Select(o =>
    {
        var quote = new Border { Style = Res.Style("QuoteStyle"), Child = Kit.Selectable(Res.Text(o.Goal, "SecondaryTextStyle")) };
        return (UIElement)Kit.Column(4, Kit.Hint(Tr.T("tasks-from-requirement-version", ("version", o.Version))), quote,
            o.Items.Count > 0 ? Kit.Hint(Tr.T("tasks-task-does") + string.Join(Tr.T("list-sep"), o.Items)) : null);
    }).ToArray());

    /// <summary>What is happening and the one thing to do about it.</summary>
    Border Now(TaskState t, StageView? stage)
    {
        var tone = stage?.Guidance.Tone ?? "neutral";
        var title = stage?.Guidance.Title ?? Tr.T("tasks-older-task-2");
        var hint = stage?.Guidance.Hint ?? Tr.T("tasks-you-can-see-its");
        if (OutsideScope(t) && t.Next is "review" or "accept" or "merge")
            (tone, title, hint) = ("danger", Tr.T("guide-resolve"), Tr.T("guide-scope-error"));
        var heading = Kit.Wrap(Kit.Pill(tone, Tr.T("tasks-now")), Kit.Strong(title));
        var text = Kit.Column(4, heading, Res.Text(hint, "SecondaryTextStyle"));
        if (t.Running is { } running)
            text.Children.Add(Kit.Hint(running.Current ?? (running.Stoppable ? Tr.T("tasks-no-new-action-yet") : Tr.T("tasks-step-quick-runs-end"))));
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
        if (t.TrialGoal != null || HasReport(t) || t.Revert != null) return card;
        // The first task anyone opens says where their part is. The tip points at the heading, so the buttons stay clear, and
        // waits for the layout so the heading has a size.
        card.Loaded += (_, _) => DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
            shell.Tip("task", heading, Tr.T("tasks-what-do-now"), Tr.T("tasks-who-s-next-which"))));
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
                var stop = Kit.Secondary("\uE71A", running.Stopping ? Tr.T("tasks-stopping") : Tr.T("tasks-stop-keep-worktree"), () => shell.Ask("stopTask", new { task = t.Id }));
                stop.IsEnabled = !running.Stopping;
                row.Children.Add(stop);
            }
            return row;
        }
        switch (t.Next)
        {
            case "review" or "accept" or "merge" when OutsideScope(t):
                row.Children.Add(Kit.Secondary("\uE8A5", Tr.T("tasks-see-phase-s-changes"), () => tags.OpenTag("changes")));
                row.Children.Add(Kit.Primary("\uE7A7", Tr.T("tasks-send-back-start-new"), () => _ = RetryAsync(t)));
                break;
            case "recover":
                row.Children.Add(Kit.Primary("\uE895", Tr.T("tasks-check-unfinished-runs"), () => Run(t, new { action = "recover" })));
                break;
            case "rework":
                row.Children.Add(Kit.Primary("\uE7A7", Tr.T("tasks-start-new-round"), () => _ = RetryAsync(t)));
                break;
            case "accept":
                // Verifying the receipt is part of reviewing what will be merged: one press does both, in one operation of the
                // host, and the merge itself stays a separate confirmation.
                row.Children.Add(Kit.Blocked(Kit.Primary("\uE8A5", Tr.T("tasks-review-what-will-be"), () => AcceptAsync(t)), t.AcceptBlocked));
                break;
            case "merge" or "resolve":
                row.Children.Add(Kit.Primary("\uE8A5", Tr.T("tasks-review-what-will-be"), () => Run(t, new { action = "prepareMerge" })));
                break;
            case "done":
                if (Revertable(t))
                    row.Children.Add(Kit.Secondary("\uE7A7", Tr.T("guide-undo"), () => Run(t, new { action = "prepareRevert" }),
                        Tr.T("tasks-first-prepares-revert-commit")));
                row.Children.Add(Kit.Secondary("\uE9D5", Tr.T("tasks-open-do-list"), () => shell.GoTo("todo")));
                break;
            case "start" or "review" when stage.Expected == null && stage.StartBlocked != null:
                if (t.Suggested is { } next && next != stage.Id)
                    row.Children.Add(Kit.Secondary("\uE72A", Tr.T("tasks-go", ("next", t.Stages?.FirstOrDefault(x => x.Id == next)?.Role ?? next)), () => Pick(t, next)));
                else row.Children.Add(Kit.Hint(stage.StartBlocked));
                break;
            case "start" or "review" when stage.Expected != "review" && stage.StartBlocked == null:
                row.Children.Add(Kit.Primary("\uE768", Tr.T("tasks-start", ("provider", Kit.Provider(stage.Provider))), () => Run(t, new { action = "implement", stage = stage.Id }),
                    $"{stage.Role} · {Kit.Provider(stage.Provider)} / {stage.Model}"));
                break;
            case "review" when stage.Expected == "review":
                if (stage.ReviewProvider != "manual")
                    row.Children.Add(Kit.Blocked(Kit.Primary("\uEA18", Tr.T("tasks-start-independent-review"), () => Run(t, new { action = "review", stage = stage.Id })), t.ReviewBlocked));
                if (stage.ReviewProvider is null or "manual")
                    row.Children.Add(stage.ReviewProvider == null
                        ? Kit.Secondary("\uE77B", Tr.T("tasks-review-by-hand"), () => tags.OpenTag("review"))
                        : Kit.Primary("\uE77B", Tr.T("tasks-review-by-hand-2"), () => tags.OpenTag("review")));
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
                var usage = s?.Usage is { Text.Length: > 0 } u ? Tr.T("tasks-phase-s-usage", ("text", u.Text)) : null;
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
            var you = Tr.T("tasks-you");
            var accepts = checker == "" ? null : checker == you ? Tr.T("tasks-review-you") : job.Length > 0 && job != you ? Tr.T("tasks-review", ("job", Tr.Data(job)), ("checker", Tr.Data(checker))) : Tr.T("tasks-review-2", ("checker", Tr.Data(checker)));
            // The role is told by its icon and name; colour is for the stage's state.
            var role = Kit.QuietIcon(Kit.RoleGlyph(s.Role));
            role.VerticalAlignment = VerticalAlignment.Center;
            AutomationProperties.SetAccessibilityView(role, Microsoft.UI.Xaml.Automation.Peers.AccessibilityView.Raw);
            var content = Kit.Column(4, Kit.Row(8, role, Kit.Strong($"{i + 1}  {s.Role}", wrap: false)), Kit.Row(8, Kit.Pill(s.Tone, s.State), Kit.Hint(doer, wrap: false)),
                accepts != null ? Kit.Hint(accepts, wrap: false, ui: true) : null);
            var button = new ToggleButton
            {
                Content = content, IsChecked = s.Id == selected?.Id, Padding = new Thickness(12), CornerRadius = new CornerRadius(8),
                HorizontalContentAlignment = HorizontalAlignment.Left, MinWidth = 168,
            };
            var duty = Kit.Duty(doer, job, checker, isolate: false);
            AutomationProperties.SetName(button, Tr.T("tasks-phase", ("role", s.Role), ("state", s.State), ("duty", duty)));
            ToolTipService.SetToolTip(button, Tr.T("tasks-text-5", ("role", s.Role), ("duty", duty)));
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
        [new("changes", "\uE8A5", Tr.T("tasks-changed-files"), t.Changes is { } c ? Files(c.Files.Count) : "", "neutral", false, KeyedStack.Version(t.Changes), () => Changes(t, null))];

    static string Files(int n) => n == 0 ? Tr.T("tasks-no-changes") : Tr.T("tasks-text-6", ("n", n));

    List<TagItem> Tags(TaskState t, StageView s)
    {
        var red = t.Redlines;
        var failed = red?.Rows?.Any(r => r.Result == "failed") == true || red?.State == "error";
        var stale = red?.Rows?.Any(r => r.Result == "stale") == true;
        var files = t.Changes?.Files.Count ?? s.Delivery?.Files.Count;
        // "没有越界" is said only after the host has checked it.
        var changed = files is { } n ? red?.Scope switch { "clean" => Tr.T("tasks-none-out-bounds", ("files", Files(n))), "violated" => Tr.T("changed-files-outside", ("files", Files(n))), _ => Files(n) }
            : t.Running != null ? Tr.T("tasks-running") : Tr.T("tasks-not-yet");
        var tests = t.Tests?.GetValueOrDefault(s.Id);
        var log = t.Log?.Rows.Count ?? 0;
        var manual = s.Expected == "review" && s.ReviewProvider is null or "manual";
        var review = s.Review is { } r ? r.Passed ? Tr.T("review-evidence-passed") : Tr.T("review-evidence-returned") : manual ? Tr.T("tasks-waiting-for-your-review") : Tr.T("tasks-not-reviewed-yet");
        var id = s.Id;
        // Three groups, in the order a person goes through a task: how it is going, what to check, and what it was set up with.
        string Progress = Tr.T("tasks-progress"), Check = Tr.T("tasks-check"), Setup = Tr.T("tasks-setup");
        return
        [
            new("log", "\uE9D9", Tr.T("tasks-activity"), log == 0 ? Tr.T("tasks-no-records-yet") : t.Log is { Pages: > 1 } pages ? Tr.T("tasks-pages", ("pages", pages.Pages)) : Tr.T("tasks-text-7", ("log", log)), t.Running != null ? "accent" : "neutral", false,
                subject, Log, Progress),
            new("delivery", "\uE7B8", Tr.T("tasks-delivery-note"), s.Delivery != null ? Tr.T("delivery-note-delivered") : Tr.T("delivery-note-pending"), s.Delivery != null ? "success" : "neutral", false,
                KeyedStack.Version(id, s.Delivery), () => Delivery(s), Progress),
            new("changes", "\uE8A5", Tr.T("tasks-changed-files"), changed, red?.Scope switch { "violated" => "danger", "clean" => "success", _ => "neutral" }, red?.Scope == "violated",
                KeyedStack.Version(id, t.Changes, s.Delivery?.Files, t.Running != null), () => Changes(t, s), Check),
            new("review", "\uEA18", Tr.T("tasks-review-evidence"), review, s.Review is { } done ? done.Passed ? "success" : "danger" : manual ? "warn" : "neutral", s.Review?.Passed == false,
                KeyedStack.Version(id, s.Review, manual, t.Stamp, t.ReviewBlocked, t.Running != null, OutsideScope(t)), () => Review(t, s, manual), Check),
            new("redlines", "\uE730", Tr.T("tasks-red-lines"), red?.State switch
                {
                    "ready" when red.Passed == red.Total => Tr.T("redlines-all-passed", ("total", red.Total)),
                    "ready" => Tr.T("redlines-count-passed", ("total", red.Total), ("passed", red.Passed)),
                    "error" => Tr.T("tasks-check-failed"), "checking" => Tr.T("tasks-checking"), _ => Tr.T("tasks-not-checked-yet"),
                },
                failed ? "danger" : stale ? "warn" : red?.State == "ready" && red.Passed == red.Total ? "success" : "neutral", failed || stale,
                KeyedStack.Version(red), () => Redlines(red), Check),
            new("tests", "\uE9F9", Tr.T("tasks-required-tests"), s.RequiredTests.Count == 0 ? Tr.T("tests-none") : Tr.T("tasks-text-9", ("count", s.RequiredTests.Count)), "neutral", false,
                KeyedStack.Version(id, s.RequiredTests, tests, t.Running != null, testsFailed, testsSent), () => Tests(t, s, tests), Check),
            new("acceptance", "\uE9D5", Tr.T("tasks-item-by-item-review"), AcceptanceCount(t.Acceptance), AcceptanceTone(t.Acceptance),
                t.Acceptance?.Rows.Any(r => r.Status == "failed") == true, KeyedStack.Version(t.Acceptance), () => AcceptanceCard(t), Check),
            new("compare", "\uE8EF", Tr.T("tasks-steps-compared"), t.Compare switch
                {
                    null => Tr.T("tasks-not-compared-yet"), { Pending: true } => Tr.T("tasks-comparing"), { Extra.Count: > 0 } c => Tr.T("tasks-outside-plan", ("count", c.Extra.Count)), _ => Tr.T("tasks-all-within-plan"),
                },
                t.Compare?.Extra.Count > 0 ? "warn" : "neutral", false, KeyedStack.Version(t.Id, t.Compare, markedFor == t.Id), () => CompareCard(t), Check),
            new("frozen", "\uE72E", Tr.T("tasks-frozen-settings"), Tr.T("tasks-set-at-dispatch-they"), "neutral", false, KeyedStack.Version(s, t.PlanBase), () => Frozen(t, s), Setup),
        ];
    }

    // ------------------------------------------------------------------ acceptance items and what the task changed

    static (string Value, string Label)[] Verdicts =>
        [("passed", Tr.T("tasks-passed")), ("failed", Tr.T("tasks-not-passed")), ("not_applicable", Tr.T("tasks-not-relevant-phase")), ("unverifiable", Tr.T("tasks-can-t-be-verified"))];

    static string VerdictLabel(string? verdict) => Verdicts.FirstOrDefault(v => v.Value == verdict).Label ?? Tr.T("tasks-no-verdict-yet");

    static (string Tone, string Label) Status(string status) => status switch
    {
        "passed" => ("success", Tr.T("tasks-passed")),
        "failed" => ("danger", Tr.T("tasks-not-passed")),
        "needs_reason" => ("warn", Tr.T("tasks-needs-reason-at-sign")),
        "waived" => ("neutral", Tr.T("tasks-reason-written")),
        _ => ("neutral", Tr.T("tasks-verdict-missing")),
    };

    static string AcceptanceCount(AcceptanceView? a)
    {
        if (a is not { Applies: true, Rows.Count: > 0 }) return Tr.T("acceptance-none");
        var done = a.Rows.Count(r => r.Status is "passed" or "waived");
        return done == a.Rows.Count ? Tr.T("tasks-text-10", ("count", a.Rows.Count)) : Tr.T("tasks-checked", ("count", a.Rows.Count), ("done", done));
    }

    static string AcceptanceTone(AcceptanceView? a) => a is not { Applies: true, Rows.Count: > 0 } ? "neutral"
        : a.Rows.Any(r => r.Status == "failed") ? "danger"
        : a.Rows.All(r => r.Status is "passed" or "waived") ? "success"
        : a.Rows.Any(r => r.Status == "needs_reason") ? "warn" : "neutral";

    /// <summary>Every acceptance item of the requirement, what each stage concluded on it and why.</summary>
    static UIElement AcceptanceCard(TaskState t)
    {
        if (t.Acceptance is not { Applies: true } a)
            return Kit.Hint(Tr.T("tasks-task-has-no-item"));
        var panel = Kit.Column(16, Kit.Explain(Tr.T("tasks-when-does-item-pass"), Tr.T("tasks-item-passes-when-at")));
        foreach (var row in a.Rows)
        {
            var (tone, label) = Status(row.Status);
            var item = Kit.Column(4, Kit.Wrap(Kit.Pill(tone, label), Kit.Strong(Tr.T("tasks-item", ("key", row.Key)))), Kit.Selectable(Res.Text(row.Text)));
            if (row.Stages.Count == 0) item.Children.Add(Kit.Hint(Tr.T("tasks-no-phase-has-given")));
            foreach (var v in row.Stages)
                item.Children.Add(Kit.Selectable(Kit.Hint(Tr.T("tasks-text-11", ("role", v.Role), ("verdictLabel", VerdictLabel(v.Verdict)), ("v", (v.Reason.Length > 0 ? " · " + v.Reason : ""))))));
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
        if (t.Compare is not { } c) return Kit.Hint(Tr.T("tasks-after-delivery-compares-steps"));
        if (c.Pending) return Kit.Hint(Tr.T("tasks-comparing-steps-actually-changed"));
        var data = shell.Data;
        UIElement Group(string label, string tone, List<string> ids)
        {
            var chips = Kit.Wrap(ids.Select(id => (UIElement)Kit.Ghost(null, data?.Has(id) == true ? $"{id} {data.Title(id)}" : id, () =>
            {
                if (shell.Data?.Has(id) != true) return;
                shell.Select(new[] { id });
                shell.Reveal(id);
            }, Tr.T("tasks-find-step-on-map"))).ToArray());
            return Kit.Column(4, Kit.Wrap(Kit.Pill(tone, label), Kit.Hint(Tr.T("todo-steps", ("count", ids.Count)))), ids.Count > 0 ? chips : Kit.Hint(Tr.T("tasks-none")));
        }
        var done = c.Planned.Where(c.Touched.Contains).ToList();
        var untouched = c.Planned.Where(id => !c.Touched.Contains(id)).ToList();
        var marked = markedFor == t.Id;
        var marks = Marks(c);
        var toggle = Kit.Secondary("\uE81E", marked ? Tr.T("tasks-clear-marks-on-map") : Tr.T("tasks-see-these-steps-on"), () =>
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
            Group(RunOverlay.MarkLabel(RunOverlay.MarkExtra), c.Extra.Count > 0 ? "warn" : "neutral", c.Extra),
            Group(RunOverlay.MarkLabel(RunOverlay.MarkDone), "accent", done),
            Group(RunOverlay.MarkLabel(RunOverlay.MarkPlanned), "neutral", untouched),
            Kit.Explain(Tr.T("tasks-what-if-steps-outside"), Tr.T("tasks-steps-changed-outside-plan")),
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
            Header = Tr.T("tasks-item-2", ("key", r.Key), ("text", r.Text)), AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 56,
            PlaceholderText = Tr.T("tasks-why-item-can-be"),
        })).ToList();
        var dialog = new ContentDialog
        {
            Title = Tr.T("tasks-these-items-weren-t"), PrimaryButtonText = Tr.T("tasks-write-reason-sign-off"), CloseButtonText = Tr.T("group-cancel"), DefaultButton = ContentDialogButton.Close,
            IsPrimaryButtonEnabled = false,
            Content = Kit.Scroll(Kit.Column(12, new UIElement[] { Kit.Hint(Tr.T("tasks-every-phase-judged-not")) }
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
        var first = Page("\uE892", Tr.T("tasks-latest"), "latest");
        var newer = Page("\uE76B", Tr.T("tasks-newer"), "newer");
        var older = Page("\uE76C", Tr.T("tasks-older"), "older");
        var last = Page("\uE893", Tr.T("tasks-earliest"), "earliest");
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
                pager.Where.Text = log.Pages > 0 && log.Page > 0 ? Tr.T("tasks-page", ("page", log.Page), ("pages", log.Pages)) : "";
                if (logPages.Child != pager.Row) logPages.Child = pager.Row;
            }
        }
        var rows = log?.Rows ?? [];
        // The empty line says whether a first action is on its way; its words are its version, so it changes with them.
        var empty = t.Running != null ? Tr.T("tasks-waiting-for-first-action") : Tr.T("tasks-no-records-yet");
        logRows.Show(rows.Count == 0
            ? new (string, string, Func<UIElement>)[] { ("empty", empty, () => Kit.Hint(empty)) }
            : rows.Select(row => (row.Seq.ToString(), KeyedStack.Version(Tr.Current, row), (Func<UIElement>)(() => Row(row)))));
    }

    static UIElement Row(LogRow row)
    {
        var icon = Kit.QuietIcon(Kit.Glyph(row.Icon));
        icon.VerticalAlignment = VerticalAlignment.Top;
        icon.Margin = new Thickness(0, 4, 0, 0);
        var head = Kit.Wrap(Kit.Strong(row.Title));
        if (row.Outcome is { } outcome) head.Children.Add(Kit.Pill(outcome.Tone, outcome.Text));
        else if (row.Live) head.Children.Add(Kit.Pill("accent", Tr.T("tasks-in-progress")));
        var body = Kit.Column(4, head);
        if (row.Detail is { Length: > 0 } text) body.Children.Add(row.Code ? Kit.Code(text) : Kit.Selectable(Res.Text(text, "SecondaryTextStyle")));
        if (row.Files.Count > 0)
        {
            var files = Kit.Column(0, Kit.Code(string.Join("\n", row.Files)));
            if (row.MoreFiles > 0) files.Children.Add(Kit.Hint(Tr.T("tasks-text-12", ("moreFiles", row.MoreFiles)).TrimStart('\r', '\n'), ui: true));
            body.Children.Add(files);
        }
        // Who did it is not a state, so the tag is quiet; only what nobody checked ("Agent 说") keeps its warning.
        var source = Kit.Pill(row.Source.Tone == "warn" ? "warn" : "neutral", row.Source.Text, row.Source.Hint);
        source.Padding = new Thickness(8, 0, 8, 1);
        var recorded = DateTimeOffset.TryParse(row.At, System.Globalization.CultureInfo.InvariantCulture, System.Globalization.DateTimeStyles.None, out var at);
        var local = at.ToLocalTime();
        var time = Kit.Hint(recorded ? Tr.Clock(local) : row.Time, wrap: false);
        ToolTipService.SetToolTip(time, recorded && Tr.Current != "zh-CN" ? local.ToString("d", Tr.Culture) + " " + Tr.Clock(local) : row.FullTime);
        time.VerticalAlignment = VerticalAlignment.Center;
        // The stored record is one click away, after the readable line.
        var raw = new HyperlinkButton { Content = row.Facts, Style = Res.Style("QuietLinkStyle"), HorizontalAlignment = HorizontalAlignment.Left };
        AutomationProperties.SetName(raw, Tr.T("tasks-see-raw-data", ("facts", row.Facts)));
        ToolTipService.SetToolTip(raw, Tr.T("todo-raw"));
        raw.Click += (_, _) =>
        {
            var view = Kit.Column(8, Kit.Strong(row.Kind), Kit.Code(row.Payload), row.PayloadCut ? Kit.Hint(Tr.T("tasks-only-first-2-000")) : null);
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
        var read = Kit.Ghost("\uE72C", t.Changes == null ? Tr.T("tasks-read-worktree-changes") : Tr.T("menu-reload"), () => shell.Ask("taskDiff"));
        read.IsEnabled = t.Running == null;
        buttons.Children.Add(read);
        if (s?.Delivery?.HasDiff == true)
            buttons.Children.Add(Kit.Ghost("\uE7B8", Tr.T("tasks-see-phase-s-changes"), () => shell.Ask("stageDiff", new { stage = s.Id }), Tr.T("tasks-files-phase-delivered")));
        var panel = Kit.Column(8, buttons);
        if (t.Changes is not { } changes)
        {
            panel.Children.Add(Kit.Hint(t.Running != null ? Tr.T("tasks-changes-are-read-once") : Tr.T("tasks-reading-actual-changes-since")));
            return panel;
        }
        if (changes.Files.Count == 0) panel.Children.Add(Kit.Hint(Tr.T("tasks-no-changes-2")));
        foreach (var file in changes.Files.Take(100)) panel.Children.Add(Kit.Mono(file));
        if (changes.Files.Count > 100) panel.Children.Add(Kit.Hint(Tr.T("tasks-text-13", ("changes", changes.Files.Count - 100))));
        if (changes.Diff.Trim().Length > 0) panel.Children.Add(new DiffView(changes.Diff, changes.Truncated));
        return panel;
    }

    UIElement Delivery(StageView s)
    {
        if (s.Delivery is not { } d) return Kit.Hint(Tr.T("tasks-phase-hasn-t-delivered"));
        return Kit.Column(8, Markdown.View(d.Note, shell), Kit.Strong(Tr.T("tasks-text-14", ("count", d.Files.Count))), Kit.Mono(string.Join("\n", d.Files)));
    }

    UIElement Review(TaskState t, StageView s, bool manual)
    {
        var panel = Kit.Column(8);
        if (s.Review is { } r)
        {
            panel.Children.Add(Kit.Wrap(Kit.Pill(r.Passed ? "success" : "danger", r.Passed ? Tr.T("tasks-passed-3") : Tr.T("tasks-sent-back-2")), Kit.Hint(Tr.T("tasks-round-3", ("who", Who(r.Reviewer)), ("attempt", r.Attempt)))));
            panel.Children.Add(Markdown.View(r.Evidence, shell));
        }
        else if (!manual) panel.Children.Add(Kit.Hint(Tr.T("tasks-phase-hasn-t-been")));
        if (!manual || t.Running != null) return panel;

        var key = $"{subject}|{s.Id}";
        var stamp = t.Stamp;
        var reason = new TextBox
        {
            Header = Tr.T("tasks-reason-for-passing-or"), Text = reasons.GetValueOrDefault(key) ?? "", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 80,
            PlaceholderText = Tr.T("tasks-say-what-you-checked"),
        };
        var seen = new CheckBox { Content = new TextBlock { Text = Tr.T("tasks-i-ve-checked-under", ("t", t.Changes?.Files.Count ?? 0)), TextWrapping = TextWrapping.Wrap } };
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
                ItemsSource = Verdicts.Select(v => v.Label).ToList(), PlaceholderText = Tr.T("tasks-choose-verdict"), MinWidth = 150,
                SelectedIndex = Array.FindIndex(Verdicts, v => v.Value == verdict),
            };
            AutomationProperties.SetName(choice, Tr.T("tasks-verdict-for-item", ("key", item.Key)));
            AutomationProperties.SetHelpText(choice, item.Text);
            var because = new TextBox { Text = written ?? "", PlaceholderText = Tr.T("tasks-basis-what-you-looked"), TextWrapping = TextWrapping.Wrap };
            AutomationProperties.SetName(because, Tr.T("tasks-basis-for-item", ("key", item.Key)));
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
            itemForm.Children.Add(Kit.Column(8, Kit.Strong(Tr.T("tasks-item", ("key", item.Key))), Kit.Selectable(Res.Text(item.Text)), choice, because));
        }
        // When the items hold for the same reason, one press records that for each item not yet decided; an item the person
        // already judged otherwise keeps its verdict and basis, and each can still be changed after.
        var allPassed = Kit.Ghost("\uE73E", Tr.T("tasks-mark-rest-as-passed"), () =>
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
        var pass = Decide("\uE73E", Tr.T("tasks-pass-by-hand"), true);
        var back = Decide("\uE7A7", Tr.T("tasks-send-back-by-hand"), false);
        var why = Kit.Hint("");
        void Check()
        {
            // The stamp ties the decision to the content on screen. If that changes, this form starts again unchecked.
            var blocked = t.ReviewBlocked ?? (stamp == null ? Tr.T("tasks-read-worktree-changes-first")
                : seen.IsChecked != true ? Tr.T("tasks-check-changes-first-then")
                : items.Any(Unanswered) ? Tr.T("tasks-every-acceptance-condition-needs")
                : reason.Text.Trim().Length == 0 ? Tr.T("tasks-fill-in-reason-first") : null);
            var failedItem = items.Any(item => itemDrafts.GetValueOrDefault(Draft(item)).Verdict == "failed");
            pass.IsEnabled = blocked == null && !failedItem && !OutsideScope(t);
            back.IsEnabled = blocked == null;
            why.Text = OutsideScope(t) ? Tr.T("guide-scope-error") : blocked ?? (failedItem ? Tr.T("tasks-one-item-was-judged") : "");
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
        Kit.Fill(panel, seen, reason, items.Count > 0 ? Kit.Column(8, Kit.Strong(Tr.T("tasks-item-by-item-review")), items.Count > 1 ? allPassed : null, itemForm) : null,
            Kit.Wrap(pass, back), why);
        return panel;
    }

    static UIElement Redlines(RedlineView? red) => red?.State switch
    {
        "error" => Kit.Selectable(Kit.Tone("danger", red.Error ?? Tr.T("tasks-check-failed"))),
        "checking" => Kit.Hint(Tr.T("tasks-checking-task-s-evidence")),
        "ready" => Kit.Fill(new StackPanel { Spacing = 12 }, (red.Rows ?? []).Select(row =>
            Kit.Column(4, Kit.Pill(row.Tone, row.Title), row.Detail.Length > 0 ? Kit.Selectable(Kit.Hint(row.Detail)) : null)).ToArray()),
        _ => Kit.Hint(Tr.T("tasks-red-lines-are-checked")),
    };

    UIElement Tests(TaskState t, StageView s, List<TestView>? tests)
    {
        if (s.RequiredTests.Count == 0) return Kit.Hint(Tr.T("tasks-no-required-tests-were"));
        if (t.Running != null) return Kit.Hint(Tr.T("tasks-tests-can-be-seen"));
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
                panel.Children.Add(Kit.Hint(Tr.T("tasks-couldn-t-read-test")));
                panel.Children.Add(Kit.Secondary("\uE72C", Tr.T("menu-reload"), () => ReadTests(t, s.Id, asked, redraw: true)));
            }
            else panel.Children.Add(Kit.Hint(Tr.T("tasks-reading-test-results")));
            foreach (var name in s.RequiredTests) panel.Children.Add(Kit.Mono(name));
            return panel;
        }
        foreach (var test in tests)
        {
            // The status says how it went. An exit code is shown only when it failed, for whoever looks into it.
            var row = Kit.Column(8, Kit.Wrap(Kit.Strong(test.Name), Kit.Pill(test.Tone, test.Status),
                test.ExitCode is { } code and not 0 ? Kit.Hint(Tr.T("tasks-exit-code", ("code", code))) : null));
            if (test.Detail.Length > 0) row.Children.Add(Kit.Selectable(Kit.Hint(test.Detail)));
            if (test.Report is { } report)
            {
                // The report goes by its file name. The folder it is in shows on hover.
                var file = Kit.Hint(Tr.T("tasks-report", ("getFileName", Path.GetFileName(report))), wrap: false);
                ToolTipService.SetToolTip(file, report);
                row.Children.Add(file);
            }
            // The map check is the program's own: it runs by itself at acceptance and has no command to edit.
            if (test.BuiltIn)
            {
                row.Children.Add(Kit.Hint(Tr.T("tasks-archmap-s-own-map")));
                panel.Children.Add(row);
                continue;
            }
            if (test.CommandHidden)
            {
                row.Children.Add(Kit.Hint(Tr.T("tasks-saved-command-contains-credentials")));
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
    string? testsAsked, testsFailed, testsSent;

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
        var programBox = new TextBox { Header = Tr.T("tasks-program"), Text = ProgramName(program), PlaceholderText = Tr.T("tasks-for-example-python"), MinWidth = 160 };
        var argsBox = new TextBox { Header = Tr.T("tasks-arguments"), Text = JoinArgs(args), PlaceholderText = Tr.T("tasks-for-example-m-pytest"), MinWidth = 260 };
        var timeoutBox = new NumberBox { Header = Tr.T("tasks-time-limit-in-seconds"), Value = timeout, Minimum = 1, Maximum = 86400, SmallChange = 30, SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Compact, MinWidth = 120 };
        // Each field says which test it belongs to; the program's full path is offered to screen readers and on hover.
        AutomationProperties.SetName(programBox, Tr.T("tasks-program-2", ("name", test.Name)));
        AutomationProperties.SetName(argsBox, Tr.T("tasks-arguments-2", ("name", test.Name)));
        AutomationProperties.SetName(timeoutBox, Tr.T("tasks-time-limit-in-seconds-2", ("name", test.Name)));
        if (Path.IsPathFullyQualified(program))
        {
            ToolTipService.SetToolTip(programBox, program);
            AutomationProperties.SetHelpText(programBox, program);
        }
        var saveAndRun = Kit.Secondary("\uE768", Tr.T("tasks-save-run"), async () =>
        {
            var name = programBox.Text.Trim().Trim('"').Trim();
            if (name.Length == 0)
            {
                shell.ShowMessage(Tr.T("tasks-enter-program-s-name"), error: true);
                return false;
            }
            // A program left as it was keeps the file it was found at, while that file is still there.
            var (exe, problem) = name == ProgramName(program) && Path.IsPathFullyQualified(program) && File.Exists(program)
                ? (program, null) : FindProgram(name, shell.Data?.Repo);
            if (exe == null)
            {
                shell.ShowMessage(problem ?? Tr.T("tasks-can-t-find-program", ("name", name)), error: true);
                return false;
            }
            if (!TrySplitArgs(argsBox.Text, out var argv))
            {
                shell.ShowMessage(Tr.T("tasks-arguments-have-unmatched-quote"), error: true);
                return false;
            }
            if (argv.Count > 512 || argv.Any(a => a.Length > 32767 || a.Contains('\0')))
            {
                shell.ShowMessage(Tr.T("tasks-at-most-512-arguments"), error: true);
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
        var run = Kit.Secondary("\uE72C", Tr.T("tasks-run-again"), () => Run(t, new { action = "runTest", stage = s.Id, name = test.Name }));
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
        var script = Tr.T("tasks-tests-can-only-run");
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
            if (!full.StartsWith(root, StringComparison.OrdinalIgnoreCase)) return (null, Tr.T("tasks-program-must-be-inside"));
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
        var review = s.ReviewProvider is null or "" ? "" : s.ReviewProvider is "manual" or "human" or "user" ? Tr.T("review-method-manual")
            : Tr.T("tasks-text-15", ("provider", Kit.Provider(s.ReviewProvider)), ("reviewModel", s.ReviewModel), ("s", (s.ReviewEffort is { Length: > 0 } e ? e : Tr.T("tasks-default-effort"))));
        Add(Tr.T("tasks-role"), Res.Text(s.Role));
        Add(Tr.T("tasks-implementation"), Res.Text(Tr.T("tasks-text-16", ("provider", Kit.Provider(s.Provider)), ("model", s.Model), ("s", (s.Effort.Length > 0 ? s.Effort : Tr.T("tasks-default-effort"))))));
        Add(Tr.T("tasks-review-3"), Res.Text(string.Join(" · ", new[] { Who(s.Reviewer), review }.Where(x => x.Length > 0))));
        Add(Tr.T("library-kind-step"), Kit.Mono(string.Join(Tr.T("list-sep"), s.Steps)));
        if (s.DependsOn.Count > 0) Add(Tr.T("tasks-delivered-first"), Res.Text(string.Join(Tr.T("list-sep"), s.DependsOn.Select(id => t.Stages?.FirstOrDefault(x => x.Id == id)?.Role ?? id))));
        Add(Tr.T("tasks-allowed-files"), Kit.Mono(string.Join("\n", s.Files)));
        return Kit.Column(12, Kit.Hint(Tr.T("tasks-frozen-at-dispatch-they")), grid, Kit.Ghost("\uE8A5", Tr.T("tasks-see-frozen-prompt-settings"), () => _ = InfoAsync(s.Id)));
    }

    // ------------------------------------------------------------------ merge

    UIElement Merge(TaskState t, MergeView m)
    {
        // Starts from what the task is called, so the usual merge needs no typing; the person can still rewrite it.
        var message = new TextBox
        {
            Header = m.External != null && m.Files.Count == 0 ? Tr.T("tasks-update-note") : Tr.T("tasks-commit-message"), Text = t.Title ?? "", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 64,
        };
        // What the press will do, in its own words: a map kept outside the code is written only by a press that says so, with its
        // diff right above.
        var (title, verb) = (m.External != null, m.Files.Count > 0) switch
        {
            (true, false) => (Tr.T("tasks-apply-map-update"), Tr.T("tasks-apply-confirmed-map-update")),
            (true, true) => (Tr.T("tasks-commit-merge-update-external"), Tr.T("tasks-commit-merge-update-external")),
            _ => (Tr.T("tasks-commit-fast-forward-merge"), Tr.T("tasks-confirm-commit-fast-forward")),
        };
        var confirm = Kit.Primary("\uE73E", verb, () =>
            Run(t, new { action = "merge", snapshot = m.Snapshot, message = message.Text.Trim(), external = m.External != null }));
        var why = Kit.Hint("");
        void Check()
        {
            var blocked = message.Text.Trim().Length == 0 ? Tr.T("tasks-fill-in-message-first") : null;
            confirm.IsEnabled = blocked == null;
            why.Text = blocked ?? "";
        }
        message.TextChanged += (_, _) => Check();
        Check();
        why.VerticalAlignment = VerticalAlignment.Center;
        var panel = Kit.Column(12, Kit.Strong(title),
            // A map-only update writes no branch, so it names none.
            m.Files.Count > 0 || m.External == null
                ? Kit.Wrap(Kit.Pill("accent", Tr.T("tasks-target-branch", ("target", m.Target))), Kit.Hint(Tr.T("tasks-round-2", ("attempt", m.Attempt))), Kit.Hint(Tr.T("tasks-merges-only-what-was")))
                : Kit.Wrap(Kit.Hint(Tr.T("tasks-round-2", ("attempt", m.Attempt))), Kit.Hint(Tr.T("tasks-applies-only-confirmed-map"))),
            m.Files.Count > 0 ? Kit.Disclosure(Tr.T("tasks-text-17", ("count", m.Files.Count)), () => Kit.Mono(string.Join("\n", m.Files))) : null);
        if (m.External is { } external)
        {
            panel.Children.Add(Kit.Inset(Kit.Column(8, Kit.Strong(m.Files.Count > 0 ? Tr.T("tasks-external-map-updated-too") : Tr.T("tasks-external-map")), Kit.Mono(external.Target),
                Kit.Hint(Tr.T("tasks-original-backed-up-task")),
                Kit.Disclosure(Tr.T("tasks-see-map-changes"), () => new DiffView(external.Diff, external.Truncated)))));
        }
        Kit.Fill(panel, message, Kit.Wrap(confirm, Kit.Secondary(null, m.Files.Count > 0 ? Tr.T("tasks-cancel-merge") : Tr.T("group-cancel"), () => shell.Ask("cancelMerge")), why));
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
            var stopped = Kit.Column(12, Kit.Strong(Tr.T("tasks-revert-merge-2")), new InfoBar
            {
                IsOpen = true, IsClosable = false, Severity = InfoBarSeverity.Error, Title = Tr.T("tasks-can-t-revert-now"), Message = r.Why ?? "",
            });
            foreach (var conflict in conflicts)
            {
                var lines = Kit.Column(4, Kit.Mono(conflict.File ?? ""));
                foreach (var commit in conflict.Commits ?? []) lines.Children.Add(Kit.Hint(Tr.T("tasks-text-18", ("when", commit.When), ("subject", commit.Subject))));
                stopped.Children.Add(Kit.Inset(lines));
            }
            if (conflicts.Count > 0) stopped.Children.Add(Kit.Hint(Tr.T("tasks-these-files-were-changed")));
            stopped.Children.Add(Details(t));
            stopped.Children.Add(Kit.Secondary(null, Tr.T("library-close"), () => Run(t, new { action = "cancelRevert" })));
            return Kit.Card(stopped);
        }
        var panel = Kit.Column(12, Kit.Strong(Tr.T("tasks-revert-merge-2")),
            Kit.Wrap(Kit.Pill("warn", Tr.T("tasks-changes-target-branch")), Kit.Hint(Tr.T("tasks-target-branch", ("target", r.Target)))),
            Res.Text(files.Count > 0
                ? Tr.T("tasks-revert-commit-added-on")
                : Tr.T("tasks-merge-put-back-before")));
        if (files.Count > 0) panel.Children.Add(Kit.Disclosure(Tr.T("tasks-put-back", ("count", files.Count)), () => Kit.Mono(string.Join("\n", files))));
        if (r.External) panel.Children.Add(Kit.Hint(Tr.T("tasks-external-map-also-goes")));
        if (r.Message is { Length: > 0 } said) panel.Children.Add(Kit.Wrap(Kit.Hint(Tr.T("tasks-revert-commit-will-say")), Kit.Selectable(Kit.Strong(said))));
        panel.Children.Add(Kit.Hint(Tr.T("tasks-revert-commit-ordinary-commit")));
        // The commit was prepared with the form; what the person writes here is why, kept in the task log.
        var message = new TextBox { Header = Tr.T("tasks-why-you-re-reverting"), AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 48, PlaceholderText = Tr.T("tasks-for-example-after-release") };
        AutomationProperties.SetName(message, Tr.T("tasks-why-you-re-reverting-2"));
        var confirm = Kit.Primary("\uE7A7", Tr.T("tasks-confirm-reverting-merge"), async () =>
        {
            var ok = await Run(t, new { action = "revert", form = r.Form, message = message.Text.Trim() });
            if (ok) Kit.Announce(this, Tr.T("tasks-merge-was-reverted"));
            return ok;
        });
        var why = Kit.Hint("");
        why.VerticalAlignment = VerticalAlignment.Center;
        void Check()
        {
            confirm.IsEnabled = message.Text.Trim().Length > 0;
            why.Text = confirm.IsEnabled ? "" : Tr.T("tasks-write-why-you-re");
        }
        message.TextChanged += (_, _) => Check();
        Check();
        Kit.Fill(panel, message, Kit.Wrap(confirm, Kit.Secondary(null, Tr.T("group-cancel"), () => Run(t, new { action = "cancelRevert" })), why));
        return Kit.Card(panel);
    }

    /// <summary>One short line; every count is on its tooltip and read with it.</summary>
    static UIElement Usage(UsageView usage)
    {
        var text = Kit.Hint(Tr.T("tasks-usage", ("line", usage.Line)));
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
            Header = Tr.T("tasks-why-start-new-round"), Text = reasons.GetValueOrDefault(key) ?? "", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 96,
            PlaceholderText = Tr.T("tasks-say-what-needs-change"),
        };
        // The boxes start at the limits this round had, so a person sees them before changing them.
        var current = Stage(t)?.Limits;
        var (actions, minutes) = LimitBoxes((int?)current?.Actions, (int?)current?.Minutes);
        var before = ReadLimits(actions, minutes);
        var dialog = new ContentDialog
        {
            Title = Tr.T("tasks-send-back-start-new-2"), PrimaryButtonText = Tr.T("tasks-new-round"), CloseButtonText = Tr.T("group-cancel"), DefaultButton = ContentDialogButton.Close,
            IsPrimaryButtonEnabled = reason.Text.Trim().Length > 0,
            Content = Kit.Column(12, Res.Text(Tr.T("tasks-worktree-its-changes-are")), reason,
                Kit.Hint(Tr.T("tasks-limits-for-new-round")), Kit.Row(12, actions, minutes)),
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
                Header = header, PlaceholderText = Tr.T("tasks-no-limit"), Minimum = 1, Maximum = 100000, SmallChange = 5, LargeChange = 50, Width = 160,
                SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Compact, Value = value ?? double.NaN,
            };
            AutomationProperties.SetName(box, header);
            AutomationProperties.SetHelpText(box, Tr.T("tasks-leave-empty-for-no"));
            return box;
        }
        return (Box(Tr.T("tasks-most-actions"), actions), Box(Tr.T("tasks-most-minutes"), minutes));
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
        var agent = new ComboBox { Header = Tr.T("tasks-agent-hand-over"), ItemsSource = agents.Select(Kit.Provider).ToList(), SelectedIndex = Math.Max(0, Array.IndexOf(agents, s.Provider)), HorizontalAlignment = HorizontalAlignment.Stretch };
        var model = new TextBox { Header = Tr.T("tasks-model-hand-over"), Text = s.Model };
        var effort = new ComboBox
        {
            Header = Tr.T("tasks-reasoning-effort"), ItemsSource = efforts.Select(e => e.Length > 0 ? e : Tr.T("tasks-model-default")).ToList(),
            SelectedIndex = Math.Max(0, Array.IndexOf(efforts, s.Effort)), HorizontalAlignment = HorizontalAlignment.Stretch,
        };
        var reason = new TextBox { Header = Tr.T("tasks-why-hand-over"), AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 80 };
        var dialog = new ContentDialog
        {
            Title = Tr.T("tasks-hand-over-phase-2", ("role", s.Role)), PrimaryButtonText = Tr.T("tasks-confirm-hand-over"), CloseButtonText = Tr.T("group-cancel"), DefaultButton = ContentDialogButton.Close, IsPrimaryButtonEnabled = false,
            Content = Kit.Scroll(Kit.Column(12, Res.Text(Tr.T("tasks-pass-phase-another-agent")), agent, model, effort, reason)),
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
        var system = new TextBox { Header = Tr.T("tasks-tracker-name") };
        var reference = new TextBox { Header = Tr.T("tasks-task-number-or-link") };
        var raw = new TextBox { Header = Tr.T("tasks-or-paste-reference-json"), AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 80 };
        var dialog = new ContentDialog
        {
            Title = Tr.T("tasks-external-tracker-reference-2"), PrimaryButtonText = Tr.T("tasks-save-reference"), SecondaryButtonText = Tr.T("tasks-import-json"), CloseButtonText = Tr.T("group-cancel"),
            IsPrimaryButtonEnabled = false, IsSecondaryButtonEnabled = false,
            Content = Kit.Scroll(Kit.Column(12, Res.Text(Tr.T("tasks-reference-kept-only-on")), system, reference, raw)),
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
            Title = shell.Host.Get<TaskInfoState>("taskInfo")?.Title ?? Tr.T("tasks-task-record"), PrimaryButtonText = Tr.T("tasks-copy"), CloseButtonText = Tr.T("library-close"), DefaultButton = ContentDialogButton.Close,
            Content = new Border { MaxHeight = 560, Child = Kit.Scroll(shown, new Thickness(0, 0, 12, 0)) },
        }.OnPrimary(() => shell.CopyText(shown.Text, Tr.T("tasks-copied-what-s-shown"))));
        infoText = null;
        await shell.Ask("closeTaskInfo");
    }

    void UpdateInfo()
    {
        if (infoText == null) return;
        var info = shell.Host.Get<TaskInfoState>("taskInfo");
        infoText.Text = info == null ? "" : info.Busy ? Tr.T("tasks-reading") : info.Text;
    }

    ActivityPanel? activity;

    async Task ActivityAsync()
    {
        if (!await shell.Ask("openActivity", new { task = true })) return;
        activity = new ActivityPanel(shell);
        activity.Refresh();
        await shell.ShowDialog(new ContentDialog
        {
            Title = Tr.T("tasks-task-questions-map-proposals"), CloseButtonText = Tr.T("library-close"),
            Content = new Border { Width = 480, Child = Kit.Scroll(activity, new Thickness(0, 0, 12, 0)) },
        });
        activity = null;
        await shell.Ask("closeActivity");
    }

    public void RefreshActivity() => activity?.Refresh();
}
