using System.Collections.ObjectModel;
using System.ComponentModel;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;

namespace ArchMap.Views;

public sealed class StepItem : INotifyPropertyChanged
{
    /// <summary>What a screen reader says for the row, including its requirement's state.</summary>
    public override string ToString() => ReqText.Length > 0 ? Tr.T("flow-requirement", ("id", Id), ("title", Title), ("reqText", ReqText)) : $"{Id} {Title}";

    // the state of the requirement this step belongs to, as on the map
    string reqKey = "";
    public string ReqText { get; private set; } = "";
    public string ReqGlyph { get; private set; } = "";
    public string ReqTip { get; private set; } = "";
    public Brush ReqBrush { get; private set; } = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
    public Visibility ReqVisibility => ReqText.Length > 0 ? Visibility.Visible : Visibility.Collapsed;

    internal void ShowRequirement(RequirementStep? mark, RequirementsState? all, ElementTheme theme)
    {
        var tip = mark == null ? "" : GraphView.RequirementTip(mark, all);
        var key = mark == null ? "" : string.Join("|", mark.State, tip, theme);
        if (key == reqKey) return;
        reqKey = key;
        if (mark == null) (ReqText, ReqGlyph, ReqTip) = ("", "", "");
        else
        {
            var (label, glyph, tone) = GraphView.RequirementLook(mark.State);
            ReqText = label;
            ReqGlyph = glyph;
            ReqTip = tip;
            ReqBrush = tone == null ? new SolidColorBrush(Palette.For(theme).Text3) : RunOverlay.Brush(tone, theme);
        }
        foreach (var name in new[] { nameof(ReqText), nameof(ReqGlyph), nameof(ReqTip), nameof(ReqBrush), nameof(ReqVisibility) }) Raise(name);
    }

    public string Id { get; init; } = "";
    public string Title { get; init; } = "";
    public string What { get; init; } = "";
    public Visibility WhatVisibility => What.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    public string SubGroup { get; init; } = "";
    public Visibility SubGroupVisibility => SubGroup.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    public string Modules { get; init; } = "";
    public Visibility ModulesVisibility => Modules.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    public Visibility RecentVisibility { get; init; } = Visibility.Collapsed;
    bool changed;
    /// <summary>Changes not yet committed fall in this step, whoever made them.</summary>
    public bool Changed { get => changed; set { if (changed != value) { changed = value; Raise(nameof(ChangedVisibility)); } } }
    public Visibility ChangedVisibility => changed ? Visibility.Visible : Visibility.Collapsed;
    public SolidColorBrush LaneBrush { get; init; } = new();

    double opacity = 1;
    public double Opacity { get => opacity; set { if (opacity != value) { opacity = value; Raise(nameof(Opacity)); } } }
    string hops = "";
    public string Hops { get => hops; set { if (hops != value) { hops = value; Raise(nameof(Hops)); Raise(nameof(HopsVisibility)); } } }
    public Visibility HopsVisibility => hops.Length > 0 ? Visibility.Visible : Visibility.Collapsed;

    // what agents are doing on this step (RunOverlay): the state as icon and word, questions, tests, claims, the preview
    string runKey = "";
    public string RunText { get; private set; } = "";
    public string RunGlyph { get; private set; } = "";
    public Visibility RunVisibility => RunText.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    public Brush RunBrush { get; private set; } = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
    public Brush OnRunBrush { get; private set; } = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
    public Brush RowTint { get; private set; } = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
    public Brush RowStroke { get; private set; } = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
    public Thickness RowStrokeThickness { get; private set; }
    public string Questions { get; private set; } = "";
    public Visibility QuestionsVisibility => Questions.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    public Brush QuestionBrush { get; private set; } = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
    public string TestText { get; private set; } = "";
    public string TestGlyph { get; private set; } = "";
    public Visibility TestVisibility => TestText.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    public Brush TestBrush { get; private set; } = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
    public string Claim { get; private set; } = "";
    public Visibility ClaimVisibility => Claim.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    public Visibility PreviewVisibility { get; private set; } = Visibility.Collapsed;
    public string PreviewText { get; private set; } = "";
    public Brush PreviewBrush { get; private set; } = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
    public string RunTip { get; private set; } = "";
    public string TestTip { get; private set; } = "";

    internal void ShowRun(StepRun? run, bool preview, string? mark, ElementTheme theme)
    {
        var kind = run?.Kind;
        var failedCount = run == null ? 0 : run.Checks.GroupBy(c => c.Key).Select(g => g.Last()).Count(c => c.Result != "通过");
        var key = string.Join("|", kind, run?.Questions.Count, run?.Test, run == null ? "" : string.Join(",", run.Claims), run?.Progress,
            run?.Failed?.Key, run?.Failed?.Result, run?.Failed?.Reason, failedCount, preview, mark, theme);
        if (key == runKey) return;
        runKey = key;
        RunText = RunOverlay.Label(kind);
        RunGlyph = RunOverlay.Glyph(kind);
        RunBrush = kind != null ? RunOverlay.Brush(kind, theme) : new SolidColorBrush(Microsoft.UI.Colors.Transparent);
        OnRunBrush = RunOverlay.OnTone(theme);
        var pal = kind == null && preview ? Palette.For(theme) : null;
        var tint = kind != null ? RunOverlay.Tone(kind, theme == ElementTheme.Dark)
            : preview ? pal!.Accent : Microsoft.UI.Colors.Transparent;
        RowTint = new SolidColorBrush(kind != null
            ? Windows.UI.Color.FromArgb((byte)(theme == ElementTheme.Dark ? 0x30 : 0x1E), tint.R, tint.G, tint.B)
            : preview ? pal!.AccentFaint : tint);
        RowStroke = new SolidColorBrush(tint);
        RowStrokeThickness = new Thickness(kind is "failed" or "undetermined" or "returned" ? 2 : kind != null || preview ? 1 : 0);
        Questions = run is { Questions.Count: > 0 } ? Tr.T("flow-text", ("count", run.Questions.Count)) : "";
        QuestionBrush = RunOverlay.Brush("question", theme);
        TestText = RunOverlay.TestLabel(run?.Test);
        TestGlyph = RunOverlay.TestGlyph(run?.Test);
        TestBrush = run?.Test != null ? RunOverlay.Brush(run.Test, theme) : new SolidColorBrush(Microsoft.UI.Colors.Transparent);
        Claim = run == null ? "" : string.Join(" · ", new[]
        {
            run.Claims.Count > 0 ? Tr.T("details-claimed-agent-says") + string.Join(Tr.T("list-sep"), run.Claims.Distinct()) : "",
            string.IsNullOrEmpty(run.Progress) ? "" : (run.Claims.Count > 0 ? Tr.T("graph-progress") : Tr.T("graph-progress-agent-says")) + run.Progress,
        }.Where(s => s.Length > 0));
        PreviewVisibility = preview ? Visibility.Visible : Visibility.Collapsed;
        PreviewText = mark != null ? RunOverlay.MarkLabel(mark) : Tr.T("graph-preview-reach");
        PreviewBrush = mark == RunOverlay.MarkExtra ? RunOverlay.Brush("stale", theme)
            : new SolidColorBrush(Palette.For(theme).AccentText);
        RunTip = run?.Failed is { } f ? Tr.T("graph-review", ("resultLabel", RunOverlay.ResultLabel(f.Result)), ("checkLabel", RunOverlay.CheckLabel(f.Key)), ("reason", f.Reason)) +
            (failedCount > 1 ? Tr.T("graph-not-passed-in-all", ("failedCount", failedCount)) : "") : RunText;
        TestTip = run?.Test switch
        {
            "stale" => Tr.T("flow-tests-expired-code-changed"),
            "red" => Tr.T("flow-tests-failed-some-bound"),
            "green" => Tr.T("flow-tests-passed-all-bound"),
            _ => "",
        };
        foreach (var name in new[] { nameof(RunText), nameof(RunGlyph), nameof(RunVisibility), nameof(RunBrush), nameof(OnRunBrush),
            nameof(RowTint), nameof(RowStroke), nameof(RowStrokeThickness), nameof(Questions), nameof(QuestionsVisibility), nameof(QuestionBrush),
            nameof(TestText), nameof(TestGlyph), nameof(TestVisibility), nameof(TestBrush), nameof(Claim), nameof(ClaimVisibility),
            nameof(PreviewVisibility), nameof(PreviewText), nameof(PreviewBrush), nameof(RunTip), nameof(TestTip) })
            Raise(name);
    }

    public event PropertyChangedEventHandler? PropertyChanged;
    void Raise(string name) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(name));
}

public sealed class StageGroup : ObservableCollection<StepItem>
{
    public TextReadingOrder NameOrder { get; init; }
    public string Id { get; init; } = "";
    public string Name { get; init; } = "";
    public string Sub { get; init; } = "";
    public SolidColorBrush LaneBrush { get; init; } = new();
    public SolidColorBrush LaneSoftBrush { get; init; } = new();
}

/// <summary>The 流程 view: every step in execution order, grouped by stage, with native multi-selection.</summary>
public sealed partial class FlowView : UserControl
{
    readonly IShell host;
    readonly Dictionary<string, StepItem> items = new();
    List<StageGroup> groups = new();
    bool syncing;
    int settling;
    readonly ListRows listRows;
    // A row asked for before the list had settled. Scrolling to it then is undone, so it waits.
    (string Id, bool Focus)? waiting;
    MapData? bound;

    public FlowView(IShell host)
    {
        this.host = host;
        InitializeComponent();
        listRows = new(List, () => host.FocusId is { } id ? items.GetValueOrDefault(id) : null);
        List.Loaded += (_, _) => Settle();
        ActualThemeChanged += (_, _) => { if (host.Data != null) SetData(host.Data); };
        RunOverlay.Changed += ShowRuns;
        // the question mark on a step opens its questions; the list item handles taps itself, so listen to handled ones too
        List.AddHandler(TappedEvent, new TappedEventHandler(OnTapped), true);
    }

    void OnOverlayChanged(object? sender, EventArgs e) => ShowRuns();

    /// <summary>The agents' work on each step, from the overlay, as the board's filter picks it.</summary>
    void ShowRuns()
    {
        var d = bound;
        if (d == null) return;
        var runs = RunOverlay.Steps(d);
        var preview = RunOverlay.Preview;
        foreach (var (id, item) in items)
            item.ShowRun(runs.GetValueOrDefault(id), preview?.Contains(id) == true, RunOverlay.Mark(id), ActualTheme);
        UpdateOpacity();
    }

    /// <summary>Each step's requirement state, or none when the person turned the marks off.</summary>
    public void ShowRequirements(RequirementsState? all)
    {
        shownRequirements = all;
        foreach (var (id, item) in items) item.ShowRequirement(all?.Steps?.GetValueOrDefault(id), all, ActualTheme);
    }

    /// <summary>Steps with changes not yet committed.</summary>
    public void SetChanged(IEnumerable<string> steps)
    {
        shownChanged = steps.ToHashSet();
        foreach (var (id, item) in items) item.Changed = shownChanged.Contains(id);
    }

    HashSet<string> shownChanged = [];

    // The requirement states last shown, so rows made again (a new map, a new theme) show them too.
    RequirementsState? shownRequirements;

    void UpdateOpacity()
    {
        var preview = RunOverlay.Preview;
        var hl = preview ?? host.Highlight;
        foreach (var (id, item) in items)
            item.Opacity = hl == null || hl.Contains(id) || (preview == null && host.SelSet.Contains(id)) ? 1 : 0.38;
    }

    void OnTapped(object sender, TappedRoutedEventArgs e)
    {
        for (var o = e.OriginalSource as DependencyObject; o != null && o != List; o = VisualTreeHelper.GetParent(o))
            if (o is FrameworkElement { Tag: "question", DataContext: StepItem item })
            {
                OpenQuestions(item.Id, e.GetPosition(List));
                e.Handled = true;
                return;
            }
    }

    void OpenQuestions(string id, Windows.Foundation.Point at)
    {
        var d = bound;
        if (d == null || !RunOverlay.Steps(d).TryGetValue(id, out var run) || run.Questions.Count == 0) return;
        var panel = new StackPanel { Spacing = 24, Width = 380 };
        panel.Children.Add(Res.Text(Tr.T("graph-open-questions", ("id", id), ("title", d.Title(id))), "AppBodyStrongTextBlockStyle"));
        foreach (var (q, task) in run.Questions) panel.Children.Add(RunPanels.Question(() => host.Data, q, task, ActualTheme));
        // Anchor to List rather than the question badge, so the flyout stays open with its confirmation after the badge hides.
        new Flyout { Content = new ScrollViewer { Content = panel, MaxHeight = 540, HorizontalScrollMode = ScrollMode.Disabled } }
            .ShowAt(List, new Microsoft.UI.Xaml.Controls.Primitives.FlyoutShowOptions { Position = at });
    }

    public void SetData(MapData d)
    {
        if (bound != null) bound.Overlay.Changed -= OnOverlayChanged;
        bound = d;
        d.Overlay.Changed += OnOverlayChanged;
        var pal = Palette.For(ActualTheme);
        items.Clear();
        groups = new();
        foreach (var s in d.Stages)
        {
            var slot = d.Slot(s.Lane);
            var lane = new SolidColorBrush(pal.LaneColor(slot));
            var bits = new List<string> { Tr.Data(d.LaneName(d.LaneOf(s.Lane))), Tr.T("todo-steps", ("count", s.Nodes.Count)) };
            if (s.Parallel) bits.Add(Tr.T("flow-parallel"));
            if (!string.IsNullOrEmpty(s.Where)) bits.Add(Tr.Data(s.Where));
            if (!string.IsNullOrEmpty(s.Handoff)) bits.Add(Tr.T("flow-hands-out", ("handoff", Tr.Data(s.Handoff))));
            var g = new StageGroup
            {
                Id = s.Id, Name = s.Main ? s.Name : Tr.Data(s.Name) + Tr.T("flow-off-main-path"),
                NameOrder = s.Main ? TextReadingOrder.DetectFromContent : TextReadingOrder.UseFlowDirection, Sub = string.Join(" · ", bits),
                LaneBrush = lane, LaneSoftBrush = new SolidColorBrush(pal.LaneSoftColor(slot)),
            };
            string? sub = null;
            foreach (var n in s.Nodes)
            {
                var links = d.LinksOf(n.Id).OrderBy(kv => Array.IndexOf(MapData.HowOrder, kv.Value.How))
                    .Select(kv => (kv.Value.How, Name: Tr.Data(d.ModById.TryGetValue(kv.Key, out var m) ? GraphLayout.ShortName(m) : kv.Key)));
                var phrases = Tr.Current == "zh-CN" ? links.Select(link => MapData.FlowLink(link.Name, link.How))
                    : links.GroupBy(link => link.How).Select(group =>
                        MapData.FlowLink(string.Join(Tr.T("list-sep"), group.Select(link => link.Name)), group.Key));
                var item = new StepItem
                {
                    Id = n.Id, Title = n.Title, What = n.What ?? "",
                    SubGroup = !string.IsNullOrEmpty(n.Group) && n.Group != sub ? n.Group! : "",
                    Modules = string.Join(" · ", phrases),
                    RecentVisibility = d.Recent.Contains(n.Id) ? Visibility.Visible : Visibility.Collapsed,
                    LaneBrush = lane,
                    Changed = shownChanged.Contains(n.Id),
                };
                sub = n.Group;
                items[n.Id] = item;
                g.Add(item);
            }
            groups.Add(g);
        }
        Settle();
        Source.Source = groups;
        ShowRuns();
        ShowRequirements(shownRequirements);
        Refresh();
    }

    /// <summary>
    /// The list drops its old rows some time after new ones are set or it is shown, and reports that as a selection change.
    /// Until it has settled, its reports are ignored, and then it is set to the window's selection.
    /// </summary>
    void Settle()
    {
        var turn = ++settling;
        DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
        {
            List.UpdateLayout();
            if (turn != settling) return;
            settling = 0;
            Refresh();
            if (waiting is { } row) Reveal(row.Id, row.Focus);
        }));
    }

    public void Refresh()
    {
        UpdateOpacity();
        foreach (var (id, item) in items)
            item.Hops = host.Traced.TryGetValue(id, out var h) ? (host.TraceDir == "up" ? $"↑{h}" : $"↓{h}") : "";
        // the list only takes selection changes while it is on screen; SetView calls Refresh again when it is shown
        if (Visibility != Visibility.Visible || !List.IsLoaded) return;
        var want = host.SelSet;
        var have = List.SelectedItems.OfType<StepItem>().Select(i => i.Id).ToHashSet();
        if (have.SetEquals(want.Where(items.ContainsKey))) return;
        syncing = true;
        try
        {
            if (want.Count == 0) List.SelectedItems.Clear();
            else
            {
                foreach (var it in List.SelectedItems.OfType<StepItem>().Where(i => !want.Contains(i.Id)).ToList()) List.SelectedItems.Remove(it);
                foreach (var id in host.Sel) if (items.TryGetValue(id, out var it) && !have.Contains(id)) List.SelectedItems.Add(it);
            }
        }
        catch (Exception) { }
        finally { syncing = false; }
    }

    public void Reveal(string id, bool focus = true)
    {
        if (!items.TryGetValue(id, out var item)) return;
        waiting = settling != 0 || !List.IsLoaded ? (id, focus) : null;
        if (waiting != null) return;
        // A page that was just shown has no rows on screen until it is laid out.
        List.UpdateLayout();
        listRows.Show(item);
        if (focus) DispatcherQueue.TryEnqueue(() => App.Guard(() => (List.ContainerFromItem(item) as ListViewItem)?.Focus(FocusState.Programmatic)));
    }

    void OnSelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (syncing || settling != 0) return;
        var ids = List.SelectedItems.OfType<StepItem>().Select(i => i.Id).ToList();
        var focus = e.AddedItems.OfType<StepItem>().LastOrDefault()?.Id ?? ids.LastOrDefault();
        // keep modules picked elsewhere when the user Ctrl-adds steps here
        var keepMods = host.Sel.Where(i => host.Data?.IsMod(i) == true);
        host.Select(ids.Concat(keepMods), focus: focus);
    }

    static StepItem? ItemOf(object source) => (source as FrameworkElement)?.DataContext as StepItem;

    void OnRightTapped(object sender, RightTappedRoutedEventArgs e)
    {
        var item = ItemOf(e.OriginalSource);
        if (item == null) return;
        if (!host.SelSet.Contains(item.Id)) host.Select(new[] { item.Id }, focus: item.Id);
        host.OpenMenu(item.Id, List, e.GetPosition(List));
        e.Handled = true;
    }

    void OnDoubleTapped(object sender, DoubleTappedRoutedEventArgs e)
    {
        var item = ItemOf(e.OriginalSource);
        if (item != null) host.Reveal(item.Id, "graph");
    }
}
