using System.Text.Json.Nodes;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Views;

/// <summary>
/// The shared to-do list: what will be changed, in which order and by whom. Only checked entries are dispatched, and nothing
/// starts before the review that follows. The second tab lists changes already recorded on the map.
/// </summary>
public sealed partial class TodoPage : UserControl
{
    readonly IShell shell;
    readonly Grid list = new();
    readonly Grid body = new() { ColumnSpacing = 16, RowSpacing = 16 };
    readonly KeyedStack cards = new(8);
    readonly Border side = new() { VerticalAlignment = VerticalAlignment.Top };
    readonly Border empty = new();
    readonly ScrollViewer scroll, history;
    readonly KeyedStack records = new(8, animate: false);
    readonly SelectorBar tabs = new();
    readonly SelectorBarItem todoTab = new() { Text = Tr.T("todo-tab") }, historyTab = new() { Text = Tr.T("todo-history-tab") };
    readonly TextBlock pageTitle = Res.Text(Tr.T("todo-title"), "AppSubtitleTextBlockStyle");
    readonly Button copy, clear;
    readonly TextBlock sub = Kit.Hint("", wrap: false);
    // A project with tasks from the strict workflow while that extension is off: says so, with the way back to them.
    readonly StackPanel strictNote = new() { Orientation = Orientation.Horizontal, Spacing = 8, Visibility = Visibility.Collapsed };
    readonly TextBlock strictText = Kit.Hint("", wrap: false);
    readonly ReviewView review;
    readonly Dictionary<string, TextBox> notes = [];
    string sideKey = "";
    int shownRecords = 40;

    public TodoPage(IShell shell)
    {
        this.shell = shell;
        IsTabStop = true;
        UseSystemFocusVisuals = false;
        tabs.Items.Add(todoTab);
        tabs.Items.Add(historyTab);
        tabs.SelectedItem = todoTab;
        tabs.SelectionChanged += (_, _) => Refresh();
        copy = Kit.Ghost("\uE8C8", "", () => _ = CopyAsync());
        clear = Kit.Ghost("\uE74D", "", () => _ = ClearAsync());
        strictNote.Children.Add(strictText);
        var strictOn = Kit.Ghost(null, "", () => shell.Ask("setExtension", new { name = "strict", on = true }));
        strictNote.Children.Add(strictOn);
        Tr.Keep(() =>
        {
            Kit.Say(copy, "\uE8C8", Tr.T("todo-copy-selected"), Tr.T("todo-copy-selected-tip"));
            Kit.Say(clear, "\uE74D", Tr.T("todo-clear"), Tr.T("todo-clear-tip"));
            Kit.Say(strictOn, null, Tr.T("todo-strict-on"), Tr.T("todo-strict-on-tip"));
        });
        var title = Kit.Column(0, pageTitle, sub, strictNote);
        var head = Kit.Split(title, Kit.Row(4, copy, clear));
        head.Padding = new Thickness(24, 12, 12, 0);

        body.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        body.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(0) });
        body.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
        body.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        body.Padding = new Thickness(24, 8, 16, 16);
        scroll = Kit.Scroll(cards, new Thickness(0, 0, 12, 0));
        body.Children.Add(scroll);
        body.Children.Add(side);
        history = Kit.Scroll(records, new Thickness(24, 8, 24, 16));
        records.MaxWidth = 960;
        records.HorizontalAlignment = HorizontalAlignment.Left;

        list.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        list.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        list.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
        tabs.Margin = new Thickness(16, 0, 0, 0);
        Grid.SetRow(tabs, 1);
        foreach (var page in new FrameworkElement[] { body, history, empty }) Grid.SetRow(page, 2);
        Kit.Fill(list, head, tabs, body, history, empty);
        review = new ReviewView(shell) { Visibility = Visibility.Collapsed };
        Content = new Grid { Children = { list, review } };
        SizeChanged += (_, e) => Arrange(e.NewSize.Width);
    }

    /// <summary>The summary stays beside the list in a wide window and moves below it in a narrow one.</summary>
    void Arrange(double width)
    {
        var wide = width >= 820;
        body.ColumnDefinitions[1].Width = new GridLength(wide ? 320 : 0);
        Grid.SetColumn(side, wide ? 1 : 0);
        Grid.SetRow(side, wide ? 0 : 1);
        body.ColumnSpacing = wide ? 16 : 0;
    }

    public bool ToggleTag(int index) => review.Visibility == Visibility.Visible && review.ToggleTag(index);

    public void Refresh()
    {
        var showReview = review.Refresh();
        if (showReview != (review.Visibility == Visibility.Visible))
        {
            review.Visibility = showReview ? Visibility.Visible : Visibility.Collapsed;
            list.Visibility = showReview ? Visibility.Collapsed : Visibility.Visible;
            Moves.Enter(showReview ? review : list, x: showReview ? 24 : -24);
        }
        if (showReview) return;
        var onHistory = tabs.SelectedItem == historyTab;
        var todos = shell.Host.Get<TodoState>("todos");
        var items = todos?.Items ?? [];
        copy.Visibility = clear.Visibility = !onHistory && items.Count > 0 ? Visibility.Visible : Visibility.Collapsed;
        // Copying for an agent is a button beside the list; one is enough. Ctrl+Shift+C still copies.
        copy.Visibility = Visibility.Collapsed;
        var taskCount = shell.Host.Get<TasksState>("tasks")?.Cards?.Count ?? 0;
        strictText.Text = Tr.T("todo-strict-tasks", ("count", taskCount));
        strictNote.Visibility = !shell.Strict && taskCount > 0 ? Visibility.Visible : Visibility.Collapsed;
        copy.IsEnabled = todos?.Selected > 0;
        // The subtitle is where things stand; an empty list has its own empty state.
        pageTitle.Text = Tr.T("todo-title");
        todoTab.Text = Tr.T("todo-tab");
        historyTab.Text = Tr.T("todo-history-tab");
        sub.Text = onHistory || items.Count == 0 ? "" : Tr.T("todo-selected", ("selected", todos!.Selected), ("total", items.Count));
        sub.Visibility = sub.Text.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
        history.Visibility = Visibility.Collapsed;
        body.Visibility = Visibility.Collapsed;
        empty.Child = null;
        if (onHistory) { ShowHistory(); return; }
        if (items.Count == 0)
        {
            empty.Child = Kit.Empty("\uE9D5", Tr.T("todo-empty"), Tr.T("todo-empty-said"),
                Kit.Secondary("\uE707", Tr.T("todo-go-graph"), () => shell.GoTo("graph")));
            cards.Clear();
            notes.Clear();
            return;
        }
        body.Visibility = Visibility.Visible;
        // The note is left out of the version: rebuilding the card would take the cursor away while typing.
        cards.Show(items.Select((item, i) => (item.Key,
            KeyedStack.Version(item with { Note = "", Basket = null }, item.Basket?.Action, item.Basket?.Goals, item.Work, i == 0, i == items.Count - 1, shell.Strict),
            (Func<UIElement>)(() => Card(item, i == 0, i == items.Count - 1)))));
        foreach (var key in notes.Keys.Where(key => items.All(item => item.Key != key)).ToList()) notes.Remove(key);
        foreach (var item in items)
            if (notes.TryGetValue(item.Key, out var box) && box.FocusState == FocusState.Unfocused && Lines(box.Text) != item.Note)
                box.Text = item.Note;
        ShowSide(todos!);
    }

    static string Lines(string text) => text.Replace("\r\n", "\n").Replace('\r', '\n');

    /// <summary>What a to-do is called aloud: its step, or for map work, its title.</summary>
    static string Label(TodoItem item) => item.Map?.Title ?? item.Step ?? "";

    Border Card(TodoItem item, bool first, bool last)
    {
        var check = new CheckBox { IsChecked = item.Checked, MinWidth = 0, Padding = new Thickness(0), VerticalAlignment = VerticalAlignment.Center };
        AutomationProperties.SetName(check, Tr.T(shell.Strict ? "todo-check-dispatch" : "todo-check-select", ("item", Label(item))));
        check.Click += (_, _) => _ = shell.Ask("checkTodo", new { key = item.Key, on = check.IsChecked == true });
        var place = new Button { Content = Kit.Mono(item.Step ?? "", wrap: false), Style = Res.Style("GhostButtonStyle"), MinHeight = 28, Padding = new Thickness(8, 2, 8, 2) };
        AutomationProperties.SetName(place, Tr.T("todo-place", ("item", Label(item))));
        ToolTipService.SetToolTip(place, Tr.T("todo-place-tip"));
        place.Click += (_, _) =>
        {
            List<string> ids = item.Targets.Count > 0 ? item.Targets : item.Step is { } step ? [step] : [];
            if (ids.FirstOrDefault(id => shell.Data?.Has(id) == true) is not { } id) { shell.ShowMessage(Tr.T("todo-not-on-map"), error: true); return; }
            shell.Select(ids, focus: id);
            shell.Reveal(id, "graph");
        };
        // Drawing a whole map has no step to point at yet.
        if (item.Map != null && string.IsNullOrEmpty(item.Step)) place.Visibility = Visibility.Collapsed;
        var title = Kit.Strong(item.Map?.Title ?? item.Title ?? (item.Basket?.Difference != null ? Tr.T("todo-approved-change") : Tr.T("todo-plan-item")), wrap: false);
        title.VerticalAlignment = VerticalAlignment.Center;
        var up = Kit.IconButton("\uE74A", Tr.T("todo-up", ("item", Label(item))), () => _ = shell.Ask("moveTodo", new { key = item.Key, up = true }));
        var down = Kit.IconButton("\uE74B", Tr.T("todo-down", ("item", Label(item))), () => _ = shell.Ask("moveTodo", new { key = item.Key, up = false }));
        var remove = Kit.IconButton("\uE74D", Tr.T("todo-remove", ("item", Label(item))), () => _ = RemoveAsync(item));
        up.IsEnabled = !first;
        down.IsEnabled = !last;
        var head = new Grid { ColumnSpacing = 8 };
        for (var i = 0; i < 4; i++)
            head.ColumnDefinitions.Add(new ColumnDefinition { Width = i == 2 ? new GridLength(1, GridUnitType.Star) : GridLength.Auto });
        var actions = Kit.Row(0, up, down, remove);
        Grid.SetColumn(place, 1);
        Grid.SetColumn(title, 2);
        Grid.SetColumn(actions, 3);
        Kit.Fill(head, check, place, title, actions);

        var pills = Kit.Wrap();
        foreach (var role in item.Roles) pills.Children.Add(Kit.Role(role, Tr.T("todo-role-tip")));
        if (item.Roles.Count == 0) pills.Children.Add(Kit.Pill("warn", Tr.T("todo-no-role"), Tr.T("todo-no-role-tip")));
        if (item.Basket?.Difference != null) pills.Children.Add(Kit.Pill("accent", Tr.T("todo-approved-change")));
        if (item.Basket is { Difference: null } basket)
        {
            if (MapData.Actions.FirstOrDefault(a => a.Key == basket.Action) is { } action) pills.Children.Add(Kit.Pill("neutral", action.Shown));
            foreach (var goal in basket.Goals) pills.Children.Add(Kit.Pill("neutral", goal));
        }
        if (item.Targets.Count > 1) pills.Children.Add(Kit.Pill("neutral", Tr.T("todo-places", ("count", item.Targets.Count)), string.Join(Tr.T("list-sep"), item.Targets)));
        if (item.Work is { } work) pills.Children.Add(Kit.Pill(work.WritesMap ? "accent" : "neutral", Tr.T(work.WritesMap ? "todo-writes-map" : "todo-keeps-map")));
        if (item.Map is { } map)
        {
            pills.Children.Add(Kit.Pill("accent", Tr.T(map.Kind == "fix" ? "todo-fix-map" : "todo-draw-map"), Tr.T("todo-map-only-tip")));
            var steps = map.Steps ?? [];
            if (steps.Count > 0) pills.Children.Add(Kit.Pill("neutral", Tr.T("todo-steps", ("count", steps.Count)), string.Join(Tr.T("list-sep"), steps)));
        }

        var panel = Kit.Column(8, head, pills);
        if (item.Editable)
        {
            var note = new TextBox
            {
                Text = item.Note, AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MaxHeight = 200, PlaceholderText = Tr.T("todo-note-placeholder"),
            };
            AutomationProperties.SetName(note, Tr.T("todo-note-name", ("item", Label(item))));
            ScrollViewer.SetVerticalScrollBarVisibility(note, ScrollBarVisibility.Auto);
            Debounced(note, text => shell.Ask("editTodo", new { key = item.Key, note = text }), item.Note);
            notes[item.Key] = note;
            panel.Children.Add(note);
        }
        else
        {
            notes.Remove(item.Key);
            var difference = item.Basket?.Difference;
            panel.Children.Add(Kit.Selectable(Res.Text(difference != null ? RunOverlay.Describe(difference) : item.Note)));
            panel.Children.Add(Kit.Hint(Tr.T("todo-approved-fixed")));
            if (difference != null) panel.Children.Add(Kit.Disclosure(Tr.T("todo-raw"), () => Kit.Mono(item.Note)));
        }
        if (item.Work is { } scope)
        {
            var count = Lines(scope.Files).Split('\n', StringSplitOptions.RemoveEmptyEntries).Length;
            panel.Children.Add(Kit.Disclosure(Tr.T("todo-files", ("count", count)), () =>
            {
                var files = new TextBox
                {
                    Text = scope.Files, AcceptsReturn = true, TextWrapping = TextWrapping.NoWrap, MinHeight = 72, MaxHeight = 160,
                    PlaceholderText = Tr.T("todo-files-placeholder"),
                };
                AutomationProperties.SetName(files, Tr.T("todo-files-name", ("item", Label(item))));
                Debounced(files, text => shell.Ask("todoFiles", new { key = item.Key, files = text }), scope.Files, onlyOnBlur: true);
                return files;
            }));
        }
        return Kit.Card(panel);
    }

    /// <summary>Saves shortly after typing stops and when the box loses focus, so nothing typed is lost.</summary>
    void Debounced(TextBox box, Func<string, Task<bool>> save, string saved, bool onlyOnBlur = false)
    {
        var last = saved;
        async void Save()
        {
            var text = Lines(box.Text);
            if (text == last) return;
            var before = last;
            last = text;
            if (!await save(text)) last = before;
        }
        var timer = new DispatcherQueueTimerWrapper(DispatcherQueue, TimeSpan.FromMilliseconds(500), Save);
        if (!onlyOnBlur) box.TextChanged += (_, _) => { if (box.FocusState != FocusState.Unfocused) timer.Restart(); else last = Lines(box.Text); };
        box.LosingFocus += (_, _) => { timer.Stop(); Save(); };
        box.Unloaded += (_, _) => { if (box.FocusState != FocusState.Unfocused) Save(); };
    }

    void ShowSide(TodoState todos)
    {
        var key = KeyedStack.Version(todos.Selected, todos.Items.Count, todos.Split, todos.Unowned, todos.Preparing, shell.Strict, shell.TeamEnabled);
        if (key == sideKey && side.Child != null) return;
        sideKey = key;
        if (!shell.Strict)
        {
            // The core: the list becomes one order with its scope, for whichever agent the person uses.
            var give = Kit.Primary("\uE8C8", Tr.T("todo-give"), () => _ = CopyAsync(), Tr.T("todo-give-tip"));
            give.HorizontalAlignment = HorizontalAlignment.Stretch;
            give.IsEnabled = todos.Selected > 0;
            side.Child = Kit.Card(Kit.Column(12, Kit.Strong(Tr.T("todo-hand-over")),
                Kit.Hint(Tr.T("todo-hand-over-said")),
                give,
                TeamButton(todos),
                Kit.Hint(Tr.T(todos.Selected == 0 ? "todo-pick-one" : "todo-changes-show"))));
            return;
        }
        var panel = Kit.Column(12, Kit.Strong(Tr.T("todo-dispatch")));
        if (todos.Split.Count == 0 && todos.Unowned.Count == 0) panel.Children.Add(Kit.Hint(Tr.T("todo-dispatch-empty")));
        foreach (var part in todos.Split)
            panel.Children.Add(Kit.Column(4, Kit.Role(part.Role), Kit.Hint(string.Join(Tr.T("list-sep"), part.Steps))));
        if (todos.Unowned.Count > 0)
            panel.Children.Add(Kit.Column(4, Kit.Pill("warn", Tr.T("todo-no-role")), Kit.Hint(string.Join(Tr.T("list-sep"), todos.Unowned))));
        var start = Kit.Primary("\uE9D5", Tr.T("todo-review"), () => shell.Ask("prepareReview", new { proposal = (int?)null }));
        start.HorizontalAlignment = HorizontalAlignment.Stretch;
        start.IsEnabled = todos.Selected > 0 && !todos.Preparing;
        panel.Children.Add(start);
        panel.Children.Add(Kit.Hint(Tr.T(todos.Preparing ? "todo-preparing" : todos.Selected == 0 ? "todo-pick-one" : "todo-review-next")));
        // Without dispatching, the same list still goes to any agent as one order.
        var copyOut = Kit.Secondary("\uE8C8", Tr.T("todo-give"), () => _ = CopyAsync(), Tr.T("todo-give-own-tip"));
        copyOut.HorizontalAlignment = HorizontalAlignment.Stretch;
        copyOut.IsEnabled = todos.Selected > 0;
        panel.Children.Add(copyOut);
        if (TeamButton(todos) is { } teamButton) panel.Children.Add(teamButton);
        side.Child = Kit.Card(panel);
    }

    Button? TeamButton(TodoState todos)
    {
        if (!shell.TeamEnabled) return null;
        var button = Kit.Secondary(null, Tr.T("team-send"), () => _ = CopyAsync(true));
        button.IsEnabled = todos.Selected > 0;
        button.HorizontalAlignment = HorizontalAlignment.Stretch;
        return button;
    }

    async Task CopyAsync(bool team = false)
    {
        var items = shell.Host.Get<TodoState>("todos")?.Items.Where(x => x.Checked).ToList();
        if (shell.Data is not { } data || items is not { Count: > 0 }) { shell.ShowMessage(Tr.T("todo-pick-first"), error: true); return; }
        // Plan items have no map note of their own, so the host writes the whole list as plain lines.
        if (items.Any(x => x.Work != null))
        {
            try
            {
                var ids = items.SelectMany(x => x.Targets.Count > 0 ? x.Targets : x.Step is { } s ? [s] : new List<string>());
                var order = (await shell.Host.CallAsync("copyTodos")).GetString() ?? "";
                if (team) { await SendTeam(order); return; }
                shell.CopyOrder(order, ids, Tr.T("todo-order-label", ("count", items.Count)), Tr.T("todo-copied", ("count", items.Count)));
            }
            catch (HostClient.HostError e) { shell.ShowMessage(e.Message, error: true); }
            return;
        }
        var baskets = items.Select(x => x.Basket ?? new Basket { Ids = x.Targets.Count > 0 ? x.Targets : [x.Step], Note = x.Note }).ToList();
        if (team) { await SendTeam(data.BasketText(baskets)); return; }
        shell.CopyOrder(data.BasketText(baskets), baskets.SelectMany(b => b.Ids), Tr.T("todo-order-label", ("count", items.Count)), Tr.T("todo-copied-paste", ("count", items.Count)));
    }

    bool confirmingTeam;

    async Task SendTeam(string order)
    {
        if (confirmingTeam) return;
        confirmingTeam = true;
        try
        {
            var repo = shell.Host.Get<ProjectState>("project")?.Repo;
            var response = await shell.Host.CallAsync("teamConfig");
            var config = JsonNode.Parse(response.GetRawText())?["config"];
            if (config == null)
            {
                shell.ShowMessage(TeamPage.T("team-config-invalid"), true);
                return;
            }
            var panel = Kit.Column(12, Kit.Strong(TeamPage.T("send-members")));
            foreach (var member in TeamPage.A(config["members"]))
            {
                var text = $"{TeamPage.DisplayName(member)} · {TeamPage.Provider(TeamPage.V(member, "client"))} · {TeamPage.ModelName(member)}";
                panel.Children.Add(Kit.Hint(text));
            }
            panel.Children.Add(Kit.Strong(TeamPage.T("send-brief")));
            var preview = string.Join("\n", order.Split('\n').Where(line => !string.IsNullOrWhiteSpace(line)).Take(6)
                .Select(line => TeamPage.SafeText(line.Length > 180 ? line[..180] + "\u2026" : line)));
            panel.Children.Add(Kit.Hint(preview));
            panel.Children.Add(Kit.Hint(TeamPage.T("send-branch")));
            panel.Children.Add(Kit.Tone("warn", TeamPage.T("send-cost")));
            var dialog = new ContentDialog
            {
                Title = TeamPage.T("send-title"), PrimaryButtonText = TeamPage.T("send-confirm"),
                CloseButtonText = Tr.T("group-cancel"), DefaultButton = ContentDialogButton.Close,
                Content = new Border { MaxHeight = 480, Child = Kit.Scroll(panel) },
            };
            AutomationProperties.SetAutomationId(dialog, "TeamSendDialog");
            if (await shell.ShowDialog(dialog) != ContentDialogResult.Primary) return;

            // A different project or changed saved team must be shown again, not silently dispatched.
            var latest = JsonNode.Parse((await shell.Host.CallAsync("teamConfig")).GetRawText())?["config"];
            if (repo != shell.Host.Get<ProjectState>("project")?.Repo || !JsonNode.DeepEquals(config, latest))
            {
                shell.ShowMessage(TeamPage.T("send-changed"), true);
                return;
            }
            if (await shell.Ask("teamRunTodos", new { order, expectedConfig = config })) shell.OpenTeamRuns();
        }
        catch (HostClient.HostError e)
        {
            shell.ShowMessage(e.Message, true);
        }
        finally
        {
            confirmingTeam = false;
        }
    }

    public void CopySelected() => _ = CopyAsync();

    async Task RemoveAsync(TodoItem item)
    {
        // A written note or an approved change cannot be got back by selecting the step again.
        if ((item.Note.Trim().Length > 0 || item.Work != null) &&
            !await shell.Confirm(Tr.T("todo-remove-ask", ("item", Label(item))), Tr.T("todo-remove-said"), Tr.T("todo-remove-do"))) return;
        await shell.Ask("removeTodo", new { key = item.Key });
    }

    async Task ClearAsync()
    {
        var keys = shell.Host.Get<TodoState>("todos")?.Items.Select(x => x.Key).ToList() ?? [];
        if (keys.Count == 0 || !await shell.Confirm(Tr.T("todo-clear-ask"), Tr.T("todo-clear-said", ("count", keys.Count)), Tr.T("todo-clear"))) return;
        // Last first: repeated entries are numbered, so removing from the end never renames one still to go.
        foreach (var key in Enumerable.Reverse(keys))
            if (!await shell.Ask("removeTodo", new { key })) return;
    }

    void ShowHistory()
    {
        var rows = shell.Data?.Doc.History ?? [];
        if (rows.Count == 0)
        {
            empty.Child = Kit.Empty("\uE81C", Tr.T("todo-history-empty"), Tr.T("todo-history-empty-said"));
            return;
        }
        history.Visibility = Visibility.Visible;
        var items = rows.Select((row, i) => (Row: row, Index: i)).Reverse().Take(shownRecords).Select(x =>
            (x.Index.ToString(), KeyedStack.Version(x.Row.At, x.Row.By, x.Row.Note, x.Row.Question, x.Row.Answer, x.Row.Ids),
                (Func<UIElement>)(() => Record(x.Row)))).ToList();
        if (rows.Count > shownRecords)
            items.Add(("more", shownRecords.ToString(), () => Kit.Ghost("\uE70D", Tr.T("todo-more"), () => { shownRecords += 40; Refresh(); })));
        records.Show(items);
    }

    Border Record(HistoryEntry row)
    {
        var text = row.Kind == "decision" ? Tr.T("todo-qa", ("question", row.Question ?? ""), ("answer", row.Answer ?? "")) : string.IsNullOrWhiteSpace(row.Note) ? Tr.T("todo-no-note") : row.Note;
        var by = string.Join(" · ", new[] { row.At, row.By ?? row.Agent, row.Rev }.Where(x => !string.IsNullOrWhiteSpace(x)));
        var ids = Kit.Fill(new WrapPanel(), row.Ids.Select(id =>
        {
            var b = new Button { Content = id, Style = Res.Style("GhostButtonStyle"), FontSize = 12, MinHeight = 24, Padding = new Thickness(8, 2, 8, 2) };
            AutomationProperties.SetName(b, Tr.T("todo-locate", ("id", id)));
            b.IsEnabled = shell.Data?.Has(id) == true;
            b.Click += (_, _) => { shell.Select(new[] { id }); shell.Reveal(id, "graph"); };
            return (UIElement)b;
        }).ToArray());
        return Kit.Card(Kit.Column(8, Kit.Hint(by), Kit.Selectable(Res.Text(text!)), row.Ids.Count > 0 ? ids : null));
    }
}
