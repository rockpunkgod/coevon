using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using System.Text.Json;

namespace ArchMap.Views;

/// <summary>The editable selection is local to this map revision. Reading the map, looking
/// inside a card and asking for an explanation never expand it.</summary>
public sealed partial class GuideView : UserControl
{
    public event Action? FeaturesReady;
    readonly IShell shell;
    readonly HashSet<int> chosen = [];
    readonly StackPanel cards = Kit.Column(10), summary = Kit.Column(12);
    readonly TextBox goal = new() { AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 80, MaxHeight = 156, MaxLength = 2000 };
    readonly TextBlock count = Kit.Hint("");
    string filter = "";
    string? addedFile;
    int columns = 1;
    GuideScope? scope;
    readonly Grid layout = new() { ColumnSpacing = 24, RowSpacing = 16, MaxWidth = 1350, HorizontalAlignment = HorizontalAlignment.Stretch };
    readonly StackPanel plan;
    readonly Button tryIt, undo, explain;
    readonly TextBlock footnote = Kit.Hint("");
    readonly Border status = new();
    readonly StackPanel head = Kit.Column(6);
    readonly Border planCard;
    MapData? project;
    Guide? guide;
    CancellationTokenSource? loading;
    int shown;
    const int PageSize = 18;

    public GuideView(IShell shell)
    {
        this.shell = shell;
        tryIt = Kit.Primary("\uE768", "", StartTrial);
        undo = Kit.Secondary("\uE7A7", "", Undo);
        explain = Kit.Ghost("\uE8BD", "", () => Explain());
        AutomationProperties.SetAutomationId(tryIt, "GuideTry");
        AutomationProperties.SetAutomationId(undo, "GuideUndo");
        AutomationProperties.SetAutomationId(explain, "GuideExplain");
        AutomationProperties.SetAutomationId(goal, "GuideGoal");
        plan = Kit.Column(14, summary, goal, Kit.Wrap(tryIt, undo), footnote, explain);
        planCard = Kit.Card(plan);
        planCard.VerticalAlignment = VerticalAlignment.Top;
        layout.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        layout.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(332) });
        layout.RowDefinitions.Add(new RowDefinition());
        layout.RowDefinitions.Add(new RowDefinition { Height = new GridLength(0) });
        var left = Kit.Scroll(cards, new Thickness(0, 0, 12, 20));
        var right = Kit.Scroll(planCard, new Thickness(0, 0, 8, 20));
        Kit.Fill(layout, left, right);
        Grid.SetColumn(right, 1);
        cards.SizeChanged += (_, _) =>
        {
            var across = Math.Clamp((int)((cards.ActualWidth + 28) / 238), 1, 4);
            if (columns != across) { columns = across; ShowCards(); }
        };
        layout.SizeChanged += (_, _) =>
        {
            bool narrow = layout.ActualWidth < 700;
            layout.ColumnDefinitions[1].Width = new GridLength(narrow ? 0 : 332);
            layout.RowDefinitions[1].Height = narrow ? new GridLength(1, GridUnitType.Star) : new GridLength(0);
            Grid.SetColumn(right, narrow ? 0 : 1);
            Grid.SetRow(right, narrow ? 1 : 0);
            layout.ColumnSpacing = narrow ? 0 : 12;
            layout.RowSpacing = narrow ? 12 : 0;
        };
        goal.TextChanged += (_, _) => UpdateActions();
        var body = new Grid { MaxWidth = 1350, Padding = new Thickness(24, 18, 16, 0), RowSpacing = 16 };
        body.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        body.RowDefinitions.Add(new RowDefinition());
        Grid.SetRow(layout, 1);
        Grid.SetRow(status, 1);
        Content = Kit.Fill(body, head, layout, status);
        Tr.Changed += Translate;
        Translate();
    }

    void Translate()
    {
        var title = Res.Text(Tr.T("nav-guide"), "AppSubtitleTextBlockStyle");
        var intro = Kit.Hint(Tr.T("guide-intro"));
        goal.Header = Tr.T("guide-goal");
        goal.PlaceholderText = Tr.T("guide-placeholder");
        Kit.Say(tryIt, "\uE768", Tr.T("guide-trial"));
        Kit.Say(undo, "\uE7A7", Tr.T("guide-undo"), Tr.T("guide-undo-tip"));
        Kit.Say(explain, "\uE8BD", Tr.T("guide-explain"), Tr.T("guide-explain-tip"));
        footnote.Text = Tr.T("guide-preview-note");
        head.Children.Clear();
        var editors = Kit.Secondary("\uE71B", Tr.T("guide-connect"), OpenEditors);
        AutomationProperties.SetAutomationId(editors, "GuideEditors");
        var signals = Kit.Ghost("\uE9D9", Tr.T("signals-title"), () => { if (project is { } map) _ = SignalPanel.Show(shell, map); });
        Kit.Fill(head, Kit.Wrap(title, count, signals, editors, Kit.Ghost("\uE707", Tr.T("guide-inspect-map"), () => shell.GoTo("graph"))), intro);
        ShowCards();
        UpdatePlan();
    }

    public void ClearProject()
    {
        loading?.Cancel();
        project = null;
        guide = null;
        chosen.Clear();
        goal.Text = "";
        count.Text = filter = "";
        addedFile = null;
        scope = null;
        cards.Children.Clear();
        summary.Children.Clear();
        layout.Visibility = Visibility.Collapsed;
        status.Child = null;
        UpdateActions();
    }

    public void FinishTrial()
    {
        chosen.Clear();
        goal.Text = "";
        ShowCards();
        UpdatePlan();
    }

    public void SetProject(MapData data)
    {
        var preserve = project is { } old && MainWindow.SamePath(old.MapPath, data.MapPath)
            && MainWindow.SamePath(old.Repo, data.Repo);
        if (!preserve) ClearProject();
        else loading?.Cancel();
        project = data;
        guide = null;
        // Never carry index-based permissions through a reload.
        chosen.Clear();
        if (Visibility == Visibility.Visible) Open();
    }

    public void Open()
    {
        if (project == null || guide != null || loading is { IsCancellationRequested: false }) { UpdateActions(); return; }
        _ = Read(project);
    }

    public void Filter(string query)
    {
        if (filter == query) return;
        filter = query;
        ShowCards();
    }

    async Task Read(MapData map)
    {
        using var request = new CancellationTokenSource();
        loading = request;
        status.Child = Kit.Row(10, new ProgressRing { IsActive = true, Height = 18, Width = 18 }, Kit.Hint(Tr.T("guide-reading")));
        layout.Visibility = Visibility.Collapsed;
        try
        {
            var result = await Engine.ReadGuideAsync(map, request.Token);
            if (request.IsCancellationRequested || project != map) return;
            if (result == null || result.Revision != map.Doc.Revision)
                throw new Engine.LoadError(Tr.T("guide-stale"));
            map.Features = guide = result;
            status.Child = null;
            layout.Visibility = Visibility.Visible;
            ShowCards();
            UpdatePlan();
            FeaturesReady?.Invoke();
        }
        catch (OperationCanceledException) { }
        catch (Exception e) when (e is Engine.LoadError or JsonException or IOException or System.ComponentModel.Win32Exception)
        {
            if (request.IsCancellationRequested || project != map) return;
            status.Child = Kit.Column(10, Kit.Hint(Tr.T("guide-unavailable")),
                Kit.Disclosure(Tr.T("guide-details"), () => Kit.Selectable(Kit.Mono(e.Message))),
                Kit.Secondary("\uE72C", Tr.T("guide-retry"), Open));
        }
        finally { if (loading == request) loading = null; }
    }

    void ShowCards()
    {
        if (guide is not { } data || project is not { } map) return;
        bool Match(string s) => s.Contains(filter, StringComparison.CurrentCultureIgnoreCase);
        var visible = Enumerable.Range(0, data.Groups.Count).Where(i =>
        {
            var g = data.Groups[i];
            return filter == "" || Match(g.Name) || Match(g.Title) || g.Routes.Any(r => Match(r.Path))
                || g.ReadOnlyFile != null && Match(g.ReadOnlyFile) || g.Files.Any(Match) || g.Ids.Any(id => Match(id) || Match(map.Title(id)));
        }).ToHashSet();
        var order = data.Diagram(visible).ToList();
        if (addedFile is { } file)
        {
            var added = order.FindIndex(i => data.Groups[i].Files.Contains(file));
            if (added > 0)
            {
                var pinned = order[added];
                order.RemoveAt(added);
                order.Insert(0, pinned);
            }
        }
        count.Text = Tr.T("guide-count", ("count", order.Count));
        cards.Children.Clear();
        shown = 0;
        if (order.Count == 0) cards.Children.Add(Kit.Hint(Tr.T("guide-empty")));
        void More()
        {
            var end = Math.Min(order.Count, shown + PageSize);
            while (shown < end)
            {
                var row = new Grid();
                var first = shown;
                for (var col = 0; col < columns; col++)
                {
                    if (col != 0) row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(28) });
                    row.ColumnDefinitions.Add(new ColumnDefinition());
                    if (shown >= order.Count) continue;
                    int i = order[shown++];
                    if (shown > first + 1 && data.Next(order[shown - 2]).Contains(i))
                    {
                        var arrow = Kit.QuietIcon("\uE72A", 18);
                        arrow.VerticalAlignment = VerticalAlignment.Center;
                        ToolTipService.SetToolTip(arrow, $"{data.Name(order[shown - 2])} → {data.Name(i)}");
                        Grid.SetColumn(arrow, col * 2 - 1);
                        row.Children.Add(arrow);
                    }
                    var tile = Card(data, map, i, col + 1 < columns && shown < order.Count ? order[shown] : -1);
                    Grid.SetColumn(tile, col * 2);
                    row.Children.Add(tile);
                }
                cards.Children.Add(row);
            }
            if (shown < order.Count)
            {
                var more = Kit.Ghost("\uE70D", Tr.T("guide-more", ("count", order.Count - shown)), () => { });
                more.Click += (_, _) => { cards.Children.Remove(more); More(); };
                cards.Children.Add(more);
            }
        }
        More();
    }

    static string Symbol(GuideGroup group) => group.Topic switch
    {
        "order" => "\uE8FD", "cart" or "checkout" => "\uE7BF", "payment" => "\uE8C7",
        "refund" => "\uE7A7", "email" => "\uE715", "profile" or "login" => "\uE77B",
        "settings" => "\uE713", "search" => "\uE721", "database" => "\uE8F1",
        _ => group.Page != "" ? "\uE774" : "\uE8F1",
    };

    Border Card(Guide data, MapData map, int i, int neighbour)
    {
        var g = data.Groups[i];
        var toggle = new ToggleButton { IsChecked = chosen.Contains(i), IsEnabled = g.Files.Count > 0,
            Padding = new Thickness(6, 4, 6, 4), MinHeight = 32 };
        AutomationProperties.SetAutomationId(toggle, "GuideSelect-" + g.Id);
        var icon = Kit.QuietIcon(Symbol(g), 20);
        icon.HorizontalAlignment = HorizontalAlignment.Left;
        var inspect = Kit.Ghost("\uE721", Tr.T("guide-details"), () =>
        {
            if (g.ReadOnlyFile != null) _ = Evidence(map, data, i);
            else shell.Enter(g.Drill);
        });
        AutomationProperties.SetAutomationId(inspect, "GuideDetails-" + g.Id);
        var evidence = g.ReadOnlyFile == null
            ? Kit.IconButton("\uE8A7", Tr.T("guide-evidence"), () => _ = Evidence(map, data, i))
            : Kit.IconButton("\uE710", Tr.T("guide-pin"), () => _ = AddFeature(map, data, i));
        AutomationProperties.SetAutomationId(evidence, (g.ReadOnlyFile == null ? "GuideEvidence-" : "GuidePin-") + g.Id);
        var title = data.Name(i);
        var titleLine = Kit.Strong(title);
        titleLine.FontSize = 17;
        titleLine.MaxLines = 2;
        titleLine.TextTrimming = TextTrimming.CharacterEllipsis;
        ToolTipService.SetToolTip(titleLine, title == g.Name ? title : $"{title}\n{g.Name}");
        var panel = Kit.Column(7, Kit.Split(icon, toggle), titleLine);
        var purpose = g.Automatic ? null : g.Ids.Select(map.Title).FirstOrDefault(s => s.Length != 0 && s != g.Name && s != g.Title);
        var label = purpose ?? data.Description(i);
        if (label.Length > 0 && label != titleLine.Text)
        {
            var line = Kit.Hint(label);
            line.MaxLines = 2;
            line.TextTrimming = TextTrimming.CharacterEllipsis;
            ToolTipService.SetToolTip(line, label);
            panel.Children.Add(line);
        }
        var more = data.Next(i).Where(next => next != neighbour).Select(data.Name)
            .Where(name => !label.Contains(name, StringComparison.CurrentCultureIgnoreCase)).Distinct().Take(2).ToList();
        if (more.Count > 0)
        {
            var line = Kit.Hint("→ " + string.Join(Tr.T("list-sep"), more));
            line.MaxLines = 2;
            line.TextTrimming = TextTrimming.CharacterEllipsis;
            ToolTipService.SetToolTip(line, line.Text);
            panel.Children.Add(line);
        }
        var body = new Grid { RowSpacing = 8 };
        body.RowDefinitions.Add(new RowDefinition());
        body.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        var footer = Kit.Wrap(inspect, evidence);
        Grid.SetRow(footer, 1);
        var card = Kit.Card(Kit.Fill(body, panel, footer));
        card.Padding = new Thickness(14, 12, 14, 10);
        void Paint()
        {
            var on = chosen.Contains(i);
            var word = Tr.T(g.Files.Count == 0 ? "guide-readonly" : on ? "guide-green" : "guide-red");
            var pill = Kit.Pill(g.Files.Count == 0 ? "neutral" : on ? "success" : "danger", word);
            if (on) card.BorderBrush = ((TextBlock)pill.Child).Foreground;
            else card.ClearValue(Border.BorderBrushProperty);
            toggle.Content = pill;
            AutomationProperties.SetName(toggle, data.Name(i) + " · " + word);
            ToolTipService.SetToolTip(toggle, Tr.T(g.Files.Count == 0 ? "guide-readonly" : on ? "guide-lock" : "guide-unlock"));
        }
        Paint();
        toggle.Click += (_, _) =>
        {
            if (project != map || guide != data) return;
            if (toggle.IsChecked == true) chosen.Add(i); else chosen.Remove(i);
            Paint();
            UpdatePlan();
        };
        return card;
    }

    async Task Evidence(MapData map, Guide data, int i)
    {
        var g = data.Groups[i];
        var list = Kit.Column(8);
        (string File, int Line)? jump = null;
        var scroll = Kit.Scroll(list);
        var dialog = new ContentDialog { Title = data.Name(i), CloseButtonText = Tr.T("library-close") };
        var entries = new List<(string Label, string File, int Line, string Target, int TargetLine)>();
        if (g.ReadOnlyFile != null) entries.Add((Tr.T("guide-not-mapped"), g.ReadOnlyFile, 0, "", 0));
        foreach (var r in g.Routes) entries.Add((r.Label, r.File, r.Line, "", 0));
        foreach (var edge in data.Links.Where(x => x.From == i || x.To == i))
        {
            var from = data.Name(edge.From);
            var to = data.Name(edge.To);
            var label = $"{from} → {to}";
            if (edge.Label.Length > 0 && edge.Label != from && edge.Label != to) label += " · " + edge.Label;
            entries.Add((label, edge.File, edge.Line, edge.TargetFile, edge.TargetLine));
        }
        foreach (var f in g.Files) entries.Add(("", f, 0, "", 0));

        void Place(string file, int line)
        {
            if (line > 0) list.Children.Add(Kit.Ghost("\uE8A7", $"{file} · {line}", () => { jump = (file, line); dialog.Hide(); }));
            else if (file.Length > 0) list.Children.Add(Kit.Selectable(Kit.Mono(file)));
        }

        // A shared component can have hundreds of callers. Search all the
        // evidence, but create controls only for the visible batches.
        void Show(string query)
        {
            list.Children.Clear();
            scroll.ChangeView(null, 0, null, true);
            bool Match(string text) => text.Contains(query, StringComparison.CurrentCultureIgnoreCase);
            var found = query.Length == 0 ? entries : entries.Where(e => Match(e.Label) || Match(e.File) || Match(e.Target)).ToList();
            if (found.Count == 0) list.Children.Add(Kit.Hint(Tr.T(query.Length == 0 ? "guide-no-links" : "guide-empty")));
            int cursor = 0;
            void More()
            {
                var end = Math.Min(found.Count, cursor + PageSize);
                while (cursor < end)
                {
                    var e = found[cursor++];
                    if (e.Label.Length > 0) list.Children.Add(Kit.Strong(e.Label));
                    Place(e.File, e.Line);
                    Place(e.Target, e.TargetLine);
                }
                if (cursor == found.Count) return;
                var more = Kit.Ghost("\uE70D", Tr.T("guide-more", ("count", found.Count - cursor)), () => { });
                AutomationProperties.SetAutomationId(more, "GuideEvidenceMore");
                more.Click += (_, _) => { list.Children.Remove(more); More(); };
                list.Children.Add(more);
            }
            More();
        }

        if (entries.Count > PageSize)
        {
            var search = new TextBox { PlaceholderText = Tr.T("guide-search") };
            AutomationProperties.SetAutomationId(search, "GuideEvidenceSearch");
            AutomationProperties.SetName(search, search.PlaceholderText);
            search.TextChanged += (_, _) => Show(search.Text.Trim());
            var panel = new Grid { RowSpacing = 12, MinWidth = 280 };
            panel.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            panel.RowDefinitions.Add(new RowDefinition());
            Grid.SetRow(scroll, 1);
            dialog.Content = Kit.Fill(panel, search, scroll);
        }
        else dialog.Content = scroll;
        Show("");
        if (g.Ids.Count > 0) dialog.SecondaryButtonText = Tr.T("guide-explain");
        if (g.ReadOnlyFile != null) dialog.PrimaryButtonText = Tr.T("guide-pin");
        var result = await shell.ShowDialog(dialog);
        if (project != map || guide != data) return;
        if (result == ContentDialogResult.Primary) await AddFeature(map, data, i);
        if (result == ContentDialogResult.Secondary) await Explain(new HashSet<int> { i });
        if (jump is { } at) shell.OpenCodeAt(at.File, at.Line);
    }

    void UpdatePlan()
    {
        summary.Children.Clear();
        if (guide is not { } data) { scope = null; UpdateActions(); return; }
        scope = data.Scope(chosen);
        var selected = string.Join(Tr.T("list-sep"), chosen.Order().Select(data.Name));
        Kit.Fill(summary, Kit.Strong(Tr.T("guide-plan")),
            chosen.Count == 0 ? Kit.Hint(Tr.T("guide-locked")) : Kit.Tone("success", Tr.T("guide-allowed", ("names", selected))));
        if (chosen.Count != 0)
        {
            if (scope.Shared.Count > 0)
                Kit.Fill(summary, Kit.Tone("warn", Tr.T("guide-stays-locked", ("names", string.Join(Tr.T("list-sep"), scope.LockedBy.Select(data.Name))))),
                    Kit.Disclosure(Tr.T("guide-locked-files"), () => Kit.Selectable(Kit.Mono(string.Join("\n", scope.Shared)))));
            var affected = data.Affected(chosen);
            summary.Children.Add(Kit.Hint(affected.Count == 0 ? Tr.T("guide-no-links")
                : Tr.T("guide-check", ("names", string.Join(Tr.T("list-sep"), affected.Select(data.Name).Distinct().Take(6))))));
            if (affected.Count > 6)
                summary.Children.Add(Kit.Disclosure(Tr.T("guide-affected-all", ("count", affected.Count)),
                    () => Kit.Selectable(Kit.Hint(string.Join("\n", affected.Select(data.Name))))));
            foreach (var e in data.Links.Where(e => e.From != e.To && (chosen.Contains(e.From) || chosen.Contains(e.To))).DistinctBy(e => (e.From, e.To)).Take(3))
                summary.Children.Add(Kit.Hint($"{data.Name(e.From)}  →  {data.Name(e.To)}"));
            summary.Children.Add(Kit.Disclosure(Tr.T("guide-file-count", ("count", scope.Files.Count)),
                () => Kit.Selectable(Kit.Mono(string.Join("\n", scope.Files)))));
            if (scope.EmptyGroup) summary.Children.Add(Kit.Tone("danger", Tr.T("guide-shared-only")));
            summary.Children.Add(Kit.Ghost(null, Tr.T("guide-clear"), () =>
            {
                chosen.Clear();
                ShowCards();
                UpdatePlan();
            }));
        }
        if (data.Coverage is { Skipped: > 0 } or { Unmatched: > 0 })
            summary.Children.Add(Kit.Hint(Tr.T("guide-incomplete", ("skipped", data.Coverage.Skipped), ("unmatched", data.Coverage.Unmatched))));
        if (data.Coverage.Limited) summary.Children.Add(Kit.Hint(Tr.T("guide-limited")));
        UpdateActions();
    }
}
