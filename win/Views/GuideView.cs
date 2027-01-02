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
    public event Action? ClearSearch;
    readonly IShell shell;
    readonly HashSet<int> chosen = [];
    readonly Dictionary<int, Action> paintLocks = new();
    readonly StackPanel cards = Kit.Column(10), summary = Kit.Column(12);
    readonly TextBox goal = new() { AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 80, MaxHeight = 156, MaxLength = 2000 };
    readonly TextBlock count = Kit.Hint("");
    enum ListMode { All, Pages, Api, Selected, Impact }
    ListMode mode;
    readonly WrapPanel filters = Kit.Wrap();
    readonly ScrollViewer left;
    string filter = "";
    string? addedFile;
    int columns = 1;
    GuideScope? scope;
    readonly Grid layout = new() { ColumnSpacing = 24, RowSpacing = 16, MaxWidth = 1350, HorizontalAlignment = HorizontalAlignment.Stretch };
    readonly StackPanel plan;
    readonly Button tryIt, undo, explain, diagnose;
    Button? rebuild;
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
        diagnose = Kit.Secondary("\uE9D9", "", () => _ = ShowDiagnostics());
        AutomationProperties.SetAutomationId(diagnose, "GuideDiagnostics");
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
        left = Kit.Scroll(cards, new Thickness(0, 0, 12, 20));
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
        filters.Children.Clear();
        var editors = Kit.Secondary("\uE71B", Tr.T("guide-connect"), OpenEditors);
        AutomationProperties.SetAutomationId(editors, "GuideEditors");
        var signals = Kit.Ghost("\uE9D9", Tr.T("signals-title"), () => { if (project is { } map) _ = SignalPanel.Show(shell, map); });
        rebuild = Kit.Ghost("\uE72C", Tr.T("guide-rebuild-map"), () =>
        {
            if (project is { } map) shell.RebuildMap(map);
        }, Tr.T("guide-rebuild-map-tip"));
        rebuild.IsEnabled = project != null;
        AutomationProperties.SetAutomationId(rebuild, "GuideRebuildMap");
        Kit.Fill(head, Kit.Wrap(title, count, diagnose, signals, editors,
            Kit.Ghost("\uE707", Tr.T("guide-inspect-map"), () => shell.GoTo("graph")), rebuild, filters), intro);
        ShowCards();
        UpdatePlan();
    }

    public void ClearProject()
    {
        loading?.Cancel();
        project = null;
        if (rebuild != null) rebuild.IsEnabled = false;
        guide = null;
        diagnose.Visibility = Visibility.Collapsed;
        chosen.Clear();
        goal.Text = "";
        count.Text = filter = "";
        mode = ListMode.All;
        filters.Children.Clear();
        addedFile = null;
        scope = null;
        cards.Children.Clear();
        paintLocks.Clear();
        summary.Children.Clear();
        layout.Visibility = Visibility.Collapsed;
        status.Child = null;
        UpdateActions();
    }

    public void FinishTrial()
    {
        chosen.Clear();
        mode = ListMode.All;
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
        if (rebuild != null) rebuild.IsEnabled = true;
        guide = null;
        diagnose.Visibility = Visibility.Collapsed;
        // Never carry index-based permissions through a reload.
        chosen.Clear();
        paintLocks.Clear();
        scope = null;
        mode = ListMode.All;
        filters.Children.Clear();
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
        left.ChangeView(null, 0, null, true);
    }

    void ChooseList(ListMode value)
    {
        mode = value;
        // A search for one file must not hide other grants or related pages.
        // Within a list the user can still narrow it with a new search.
        if (filter.Length != 0)
        {
            filter = "";
            ClearSearch?.Invoke();
        }
        ShowCards();
        left.ChangeView(null, 0, null, true);
    }

    void ShowFilters(Guide data)
    {
        var many = data.Groups.Count > PageSize;
        filters.Visibility = many || chosen.Count > 0 || filter.Length != 0 ? Visibility.Visible : Visibility.Collapsed;
        void Option(ListMode value, string title)
        {
            var button = new ToggleButton { Content = Tr.T(title), Tag = value };
            AutomationProperties.SetAutomationId(button, "GuideFilter" + value);
            button.Click += (_, _) => ChooseList(value);
            filters.Children.Add(button);
        }
        if (filters.Children.Count == 0)
        {
            Option(ListMode.All, "guide-filter-all");
            if (many && data.Groups.Any(g => g.Page.Length != 0)) Option(ListMode.Pages, "guide-filter-pages");
            if (many && data.Groups.Any(g => g.IsApi)) Option(ListMode.Api, "guide-filter-api");
            Option(ListMode.Selected, "guide-filter-selected");
            Option(ListMode.Impact, "guide-filter-impact");
        }
        foreach (var button in filters.Children.OfType<ToggleButton>())
        {
            button.IsChecked = (ListMode)button.Tag == mode;
            button.IsEnabled = chosen.Count > 0 || (ListMode)button.Tag is not (ListMode.Selected or ListMode.Impact);
        }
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
        ShowFilters(data);
        bool Match(string s) => s.Contains(filter, StringComparison.CurrentCultureIgnoreCase);
        var all = Enumerable.Range(0, data.Groups.Count);
        IEnumerable<int> subset = mode switch
        {
            ListMode.Pages => all.Where(i => data.Groups[i].Page.Length > 0),
            ListMode.Api => all.Where(i => data.Groups[i].IsApi),
            ListMode.Selected => chosen,
            ListMode.Impact => chosen.Concat(data.Affected(chosen)),
            _ => all,
        };
        var visible = subset.Where(i =>
        {
            var g = data.Groups[i];
            return filter == "" || Match(g.Name) || Match(data.Name(i)) || g.Routes.Any(r => Match(r.Label))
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
        paintLocks.Clear();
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
                    var tile = Card(data, map, i, col + 1 < columns && shown < order.Count ? order[shown] : -1,
                        mode == ListMode.Impact ? visible : null);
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

    Border Card(Guide data, MapData map, int i, int neighbour, IReadOnlySet<int>? context)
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
        if (g.EvidenceOnly) evidence.Visibility = Visibility.Collapsed;
        var title = data.Name(i);
        var titleLine = Kit.Strong(title);
        titleLine.FontSize = 17;
        titleLine.MaxLines = 2;
        titleLine.TextTrimming = TextTrimming.CharacterEllipsis;
        ToolTipService.SetToolTip(titleLine, title == g.Name ? title : $"{title}\n{g.Name}");
        var panel = Kit.Column(7, Kit.Split(icon, toggle), titleLine);
        var purpose = g.Automatic ? null : g.Ids.Select(map.Title).FirstOrDefault(s => s.Length != 0 && s != g.Name && s != g.Title);
        var label = purpose ?? data.Description(i, context);
        if (label.Length > 0 && label != titleLine.Text)
        {
            var line = Kit.Hint(label);
            line.MaxLines = 2;
            line.TextTrimming = TextTrimming.CharacterEllipsis;
            ToolTipService.SetToolTip(line, label);
            panel.Children.Add(line);
        }
        var more = data.Next(i).Where(next => next != neighbour && context?.Contains(next) != false).Select(data.Name)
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
            var blocked = on && scope?.Blocked.Contains(i) == true;
            var word = Tr.T(g.Files.Count == 0 ? "guide-readonly" : blocked ? "guide-pending" : on ? "guide-green" : "guide-red");
            var pill = Kit.Pill(g.Files.Count == 0 ? "neutral" : blocked ? "warn" : on ? "success" : "danger", word);
            if (on) card.BorderBrush = ((TextBlock)pill.Child).Foreground;
            else card.ClearValue(Border.BorderBrushProperty);
            toggle.Content = pill;
            AutomationProperties.SetName(toggle, data.Name(i) + " · " + word);
            ToolTipService.SetToolTip(toggle, Tr.T(g.Files.Count == 0 ? "guide-readonly" : blocked ? "guide-unpick" : on ? "guide-lock" : "guide-unlock"));
        }
        Paint();
        if (g.Shared.Count != 0) paintLocks[i] = Paint;
        toggle.Click += (_, _) =>
        {
            if (project != map || guide != data) return;
            if (toggle.IsChecked == true) chosen.Add(i); else chosen.Remove(i);
            UpdatePlan();
            if (mode is ListMode.Selected or ListMode.Impact)
            {
                if (chosen.Count == 0) mode = ListMode.All;
                ShowCards();
            }
            else
            {
                Paint();
                foreach (var other in g.Shared) paintLocks.GetValueOrDefault(other)?.Invoke();
                ShowFilters(data);
            }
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
        if (g.ReadOnlyFile != null && !g.EvidenceOnly) dialog.PrimaryButtonText = Tr.T("guide-pin");
        var result = await shell.ShowDialog(dialog);
        if (project != map || guide != data) return;
        if (result == ContentDialogResult.Primary) await AddFeature(map, data, i);
        if (result == ContentDialogResult.Secondary) await Explain(new HashSet<int> { i });
        if (jump is { } at) shell.OpenCodeAt(at.File, at.Line);
    }

    void UpdatePlan()
    {
        summary.Children.Clear();
        diagnose.Visibility = guide?.Diagnostics == null ? Visibility.Collapsed : Visibility.Visible;
        if (guide is not { } data) { scope = null; UpdateActions(); return; }
        var issues = data.Diagnostics is { } report ? report.Errors + report.Review : 0;
        Kit.Say(diagnose, "\uE9D9", Tr.T("guide-diagnose") + (issues > 0 ? $" · {issues}" : ""));
        scope = data.Scope(chosen);
        var selected = string.Join(Tr.T("list-sep"), chosen.Order().Take(3).Select(data.Name));
        Kit.Fill(summary, Kit.Strong(Tr.T("guide-plan")),
            chosen.Count == 0 ? Kit.Hint(Tr.T("guide-locked")) : Kit.Tone(scope.EmptyGroup ? "warn" : "success",
                chosen.Count <= 3 ? Tr.T(scope.EmptyGroup ? "guide-picked" : "guide-allowed", ("names", selected))
                : Tr.T("guide-allowed-count", ("count", chosen.Count))));
        if (chosen.Count != 0)
        {
            if (scope.Shared.Count > 0)
                Kit.Fill(summary, Kit.Tone("warn", Tr.T("guide-stays-locked", ("names", string.Join(Tr.T("list-sep"), scope.LockedBy.Select(data.Name))))),
                    Kit.Disclosure(Tr.T("guide-locked-files"), () => Kit.Selectable(Kit.Mono(string.Join("\n", scope.Shared)))));
            var affected = data.Affected(chosen);
            var partial = chosen.Any(i => data.Groups[i].AffectedLimited);
            if (affected.Count > 0)
                summary.Children.Add(Kit.Hint(Tr.T("guide-check", ("names", string.Join(Tr.T("list-sep"), affected.Take(3).Select(data.Name))))));
            else if (!partial) summary.Children.Add(Kit.Hint(Tr.T("guide-no-links")));
            if (affected.Count > 3)
                summary.Children.Add(Kit.Ghost("\uE8A7", Tr.T("guide-affected-all", ("count", affected.Count)), () => ChooseList(ListMode.Impact)));
            if (partial) summary.Children.Add(Kit.Tone("warn", Tr.T("guide-impact-limited")));
            foreach (var e in data.Links.Where(e => e.From != e.To && e.Kind is not ("mount" or "reexport") && (chosen.Contains(e.From) || chosen.Contains(e.To))).DistinctBy(e => (e.From, e.To)).Take(2))
                summary.Children.Add(Kit.Hint($"{data.Name(e.From)}  →  {data.Name(e.To)}"));
            summary.Children.Add(Kit.Disclosure(Tr.T("guide-file-count", ("count", scope.Files.Count)),
                () => Kit.Selectable(Kit.Mono(string.Join("\n", scope.Files)))));
            if (scope.EmptyGroup) summary.Children.Add(Kit.Tone("danger", Tr.T("guide-shared-only")));
            summary.Children.Add(Kit.Ghost(null, Tr.T("guide-clear"), () =>
            {
                chosen.Clear();
                ChooseList(ListMode.All);
                UpdatePlan();
            }));
        }
        if (issues > 0)
            summary.Children.Add(Kit.Tone(data.Diagnostics!.Errors > 0 ? "danger" : "warn",
                Tr.T("guide-diag-issues", ("errors", data.Diagnostics.Errors), ("review", data.Diagnostics.Review))));
        else if (data.Coverage is { Skipped: > 0 } or { Unmatched: > 0 })
            summary.Children.Add(Kit.Hint(Tr.T("guide-incomplete", ("skipped", data.Coverage.Skipped), ("unmatched", data.Coverage.Unmatched))));
        if (data.Coverage.Limited) summary.Children.Add(Kit.Hint(Tr.T("guide-limited")));
        UpdateActions();
    }
}
