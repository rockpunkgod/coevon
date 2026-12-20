using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Automation.Provider;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media.Animation;

namespace ArchMap.Ui;

/// <summary>
/// A page's sections as rows, the way Windows Settings lists them: each row says what it holds and how it stands in a few plain
/// words, and opens in place below its heading. Rows may sit under short group headings. Any number of rows can be open, and a
/// problem opens its row by itself the first time it appears. Pages with many sections use this; a card with two or three
/// things folded away keeps the compact <see cref="TagStrip"/>.
/// </summary>
public sealed partial class SectionList : UserControl
{
    const string Down = "\uE70D", Up = "\uE70E";

    sealed class Row
    {
        public required Border Card;
        public required SectionHead Head;
        public required FontIcon Icon, Arrow;
        public required TextBlock Name;
        public required Border Summary, Body;
        public string SummaryKey = "";
        // The version built into the body; null until something is, since "" is a real version (content built once).
        public string? Built;
        // A body on its way closed: it stays visible until its height reaches nothing.
        public bool Closing;
        // The animation running on the body, if any, and a count that each new one or each stop moves on, so the end of one
        // that was replaced does nothing.
        public Storyboard? Motion;
        public int Turn;
    }

    readonly StackPanel panel = new() { Spacing = 4 };
    readonly Dictionary<string, Row> rows = [];
    readonly Dictionary<string, TextBlock> headings = [];
    readonly HashSet<string> open = [];
    // Problems already shown. Closing one must not make it spring open again on the next update.
    readonly HashSet<string> shown = [];
    readonly string[] openFirst;
    IReadOnlyList<TagItem> items = [];
    // Nothing is shown yet, so any first subject, even an empty one, is new.
    string? scope;

    public event Action<string>? Opened;

    /// <param name="openFirst">Rows that are open when a new subject is shown.</param>
    public SectionList(params string[] openFirst)
    {
        this.openFirst = openFirst;
        Content = panel;
    }

    /// <param name="subject">What the rows describe. A new subject starts with only the first rows open.</param>
    /// <param name="first">One more row to open, for a new subject or when it first appears.</param>
    /// <param name="startCollapsed">The parent already explains any problems. Only open explicitly requested rows.</param>
    public void Show(string subject, IReadOnlyList<TagItem> next, string? first = null, bool startCollapsed = false)
    {
        // Another subject: what the rows showed belongs to the last one, so each lets go of its content and any animation, and
        // the rows that open for the new subject are simply there rather than playing their opening again.
        var fresh = scope != subject;
        if (fresh)
        {
            scope = subject;
            open.Clear();
            if (!startCollapsed) open.UnionWith(openFirst);
            shown.Clear();
            foreach (var row in rows.Values) Clear(row);
        }
        if (first != null && shown.Add("first|" + first)) open.Add(first);
        items = next;
        if (!startCollapsed)
            foreach (var item in next)
                if (item.Problem && shown.Add(item.Id + "|" + item.Count)) open.Add(item.Id);
        Draw(animate: !fresh);
    }

    /// <summary>Opens a row and, once it is laid out, brings it into view.</summary>
    public void OpenTag(string id)
    {
        if (items.All(item => item.Id != id)) return;
        if (open.Add(id))
        {
            Draw();
            Opened?.Invoke(id);
        }
        if (rows.TryGetValue(id, out var row))
            DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
            {
                if (row.Card.IsLoaded) row.Card.StartBringIntoView(new BringIntoViewOptions { AnimationDesired = Motion.Enabled, VerticalAlignmentRatio = 0.1 });
            }));
    }

    /// <summary>Alt+1…6: opens the numbered row, or closes it when it is open.</summary>
    public bool Toggle(int index)
    {
        if (index < 0 || index >= items.Count) return false;
        Press(items[index].Id);
        return true;
    }

    void Press(string id)
    {
        var opening = open.Add(id);
        if (!opening) open.Remove(id);
        Draw();
        if (opening) Opened?.Invoke(id);
    }

    /// <param name="animate">Whether rows that open now grow into place; not for a subject just shown.</param>
    void Draw(bool animate = true)
    {
        var wanted = new List<UIElement>();
        string? group = null;
        for (var i = 0; i < items.Count; i++)
        {
            var item = items[i];
            if (item.Group is { } name && name != group)
            {
                group = name;
                if (!headings.TryGetValue(name, out var heading)) headings[name] = heading = Heading(name);
                heading.Margin = new Thickness(4, wanted.Count == 0 ? 0 : 24, 0, 4);
                wanted.Add(heading);
            }
            if (!rows.TryGetValue(item.Id, out var row)) rows[item.Id] = row = Create(item.Id);
            Fill(row, item, i, animate);
            wanted.Add(row.Card);
        }
        // A row that is not shown any more lets go of what it showed, so it is built afresh if it comes back.
        foreach (var (id, row) in rows)
            if (items.All(item => item.Id != id)) Clear(row);
        // What stays is moved, not rebuilt, so focus and open content stay where they are.
        for (var i = 0; i < wanted.Count; i++)
        {
            var at = panel.Children.IndexOf(wanted[i]);
            if (at == i) continue;
            if (at >= 0) panel.Children.RemoveAt(at);
            panel.Children.Insert(i, wanted[i]);
        }
        while (panel.Children.Count > wanted.Count) panel.Children.RemoveAt(panel.Children.Count - 1);
    }

    static TextBlock Heading(string name)
    {
        var heading = Kit.Strong(name, wrap: false);
        AutomationProperties.SetHeadingLevel(heading, AutomationHeadingLevel.Level3);
        return heading;
    }

    Row Create(string id)
    {
        var icon = new FontIcon { FontSize = 16, VerticalAlignment = VerticalAlignment.Center };
        var name = new TextBlock { VerticalAlignment = VerticalAlignment.Center, TextWrapping = TextWrapping.NoWrap };
        var summary = new Border { VerticalAlignment = VerticalAlignment.Center, HorizontalAlignment = HorizontalAlignment.Right };
        var arrow = new FontIcon { FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Glyph = Down };
        var line = new Grid { ColumnSpacing = 12 };
        foreach (var width in new[] { GridLength.Auto, GridLength.Auto, new GridLength(1, GridUnitType.Star), GridLength.Auto })
            line.ColumnDefinitions.Add(new ColumnDefinition { Width = width });
        Grid.SetColumn(name, 1);
        Grid.SetColumn(summary, 2);
        Grid.SetColumn(arrow, 3);
        Kit.Fill(line, icon, name, summary, arrow);
        var head = new SectionHead
        {
            Content = line, Style = Res.Style("GhostButtonStyle"), HorizontalAlignment = HorizontalAlignment.Stretch,
            HorizontalContentAlignment = HorizontalAlignment.Stretch, Padding = new Thickness(16, 12, 16, 12), MinHeight = 48,
        };
        head.Click += (_, _) => Press(id);
        head.Toggled = () => Press(id);
        var body = new Border { Padding = new Thickness(16, 0, 16, 16), Visibility = Visibility.Collapsed };
        var card = new Border { Style = Res.Style("CardStyle"), Padding = new Thickness(0), Child = Kit.Column(0, head, body) };
        return new Row { Card = card, Head = head, Icon = icon, Arrow = arrow, Name = name, Summary = summary, Body = body };
    }

    static void Clear(Row row)
    {
        Stop(row);
        row.Closing = false;
        row.Body.Visibility = Visibility.Collapsed;
        row.Body.Child = null;
        row.Built = null;
    }

    void Fill(Row row, TagItem item, int index, bool animate)
    {
        var isOpen = open.Contains(item.Id);
        row.Icon.Glyph = item.Glyph;
        row.Name.Text = item.Name;
        row.Arrow.Glyph = isOpen ? Up : Down;
        row.Head.CornerRadius = isOpen ? new CornerRadius(7, 7, 0, 0) : new CornerRadius(7);
        var key = $"{item.Tone}|{item.Count}";
        if (key != row.SummaryKey)
        {
            row.SummaryKey = key;
            // A state has its colour; an ordinary count is quiet.
            var text = item.Tone is "neutral" or "" ? Kit.Hint(item.Count, wrap: false) : Kit.Tone(item.Tone, item.Count, wrap: false);
            text.TextTrimming = TextTrimming.CharacterEllipsis;
            text.TextAlignment = TextAlignment.Right;
            row.Summary.Child = item.Count.Length > 0 ? text : null;
        }
        AutomationProperties.SetName(row.Head, item.Count.Length > 0 ? $"{item.Name} {item.Count}" : item.Name);
        row.Head.Expanded = isOpen;
        // The whole state shows on hover too, for when a narrow pane cuts it short.
        var said = item.Count.Length > 0 ? Tr.T("section-summary", ("name", item.Name), ("summary", item.Count)) : item.Name;
        var action = Tr.T(isOpen ? "section-collapse" : "section-expand");
        ToolTipService.SetToolTip(row.Head, index < 6
            ? Tr.T("section-tip-shortcut", ("summary", said), ("action", action), ("number", index + 1))
            : Tr.T("section-tip", ("summary", said), ("action", action)));
        if (!isOpen)
        {
            Close(row);
            return;
        }
        // Opened again while closing: it grows back from where it is.
        var reversing = row.Closing;
        var opening = row.Body.Visibility != Visibility.Visible || reversing;
        row.Body.Visibility = Visibility.Visible;
        if (row.Built != item.Version)
        {
            row.Built = item.Version;
            var divider = new Border { Height = 1, Style = Res.Style("DividerStyle"), Margin = new Thickness(-16, 0, -16, 12) };
            row.Body.Child = Kit.Column(0, divider, item.Build());
        }
        if (opening && animate) Open(row, reversing);
    }

    // A section opens and closes the way a disclosure does: its height grows from nothing to what it holds, or shrinks back,
    // so what is below it moves along instead of jumping. With motion reduced it is there or gone at once.
    const int Disclose = 200;

    /// <param name="reversing">It was closing: it grows back from the height it has reached.</param>
    static void Open(Row row, bool reversing)
    {
        var body = row.Body;
        // Where it starts, read before the closing animation lets go of the height.
        var from = reversing ? Math.Max(0, body.ActualHeight) : 0;
        Stop(row);
        row.Closing = false;
        // Not laid out yet, or motion reduced: it is simply there.
        if (!Motion.Enabled || row.Card.ActualWidth <= 2) return;
        // Measured with no height of its own, so the full height of what it holds is the target.
        body.Measure(new Windows.Foundation.Size(row.Card.ActualWidth - 2, double.PositiveInfinity));
        var to = body.DesiredSize.Height;
        if (to <= from) return;
        Animate(row, from, to, () => { });
        if (!reversing) Moves.Enter(body, y: -8, milliseconds: 167);
    }

    static void Close(Row row)
    {
        var body = row.Body;
        if (row.Closing) return;
        if (!Motion.Enabled || body.Visibility != Visibility.Visible || body.ActualHeight <= 0)
        {
            Clear(row);
            return;
        }
        // From the height it has now, also when it was still opening.
        var from = body.ActualHeight;
        Stop(row);
        row.Closing = true;
        Animate(row, from, 0, () => Clear(row));
    }

    /// <summary>Stops what runs on the body, so its height is its own again, and makes the end of that animation do nothing.</summary>
    static void Stop(Row row)
    {
        row.Turn++;
        row.Motion?.Stop();
        row.Motion = null;
        row.Body.ClearValue(HeightProperty);
    }

    static void Animate(Row row, double from, double to, Action done)
    {
        var grow = new DoubleAnimation
        {
            From = from, To = to, Duration = TimeSpan.FromMilliseconds(Disclose), EnableDependentAnimation = true,
            EasingFunction = new CubicEase { EasingMode = EasingMode.EaseOut },
        };
        Storyboard.SetTarget(grow, row.Body);
        Storyboard.SetTargetProperty(grow, "Height");
        var story = new Storyboard();
        story.Children.Add(grow);
        var turn = ++row.Turn;
        story.Completed += (_, _) =>
        {
            // Replaced or stopped since: nothing to finish.
            if (turn != row.Turn) return;
            row.Motion = null;
            story.Stop();
            row.Body.ClearValue(HeightProperty);
            done();
        };
        row.Motion = story;
        story.Begin();
    }
}

/// <summary>
/// A section's heading: a button that a screen reader also knows as something that expands and collapses, and hears change.
/// </summary>
public sealed partial class SectionHead : Button
{
    bool expanded;

    /// <summary>What expanding or collapsing through the screen reader does: the same as a press.</summary>
    public Action? Toggled { get; set; }

    public bool Expanded
    {
        get => expanded;
        set
        {
            if (expanded == value) return;
            expanded = value;
            if (FrameworkElementAutomationPeer.FromElement(this) is HeadPeer peer)
                peer.RaisePropertyChangedEvent(ExpandCollapsePatternIdentifiers.ExpandCollapseStateProperty,
                    value ? ExpandCollapseState.Collapsed : ExpandCollapseState.Expanded,
                    value ? ExpandCollapseState.Expanded : ExpandCollapseState.Collapsed);
        }
    }

    protected override AutomationPeer OnCreateAutomationPeer() => new HeadPeer(this);

    sealed partial class HeadPeer(SectionHead owner) : ButtonAutomationPeer(owner), IExpandCollapseProvider
    {
        public ExpandCollapseState ExpandCollapseState => owner.Expanded ? ExpandCollapseState.Expanded : ExpandCollapseState.Collapsed;

        public void Expand() { if (!owner.Expanded) owner.Toggled?.Invoke(); }

        public void Collapse() { if (owner.Expanded) owner.Toggled?.Invoke(); }

        protected override object GetPatternCore(PatternInterface pattern) =>
            pattern == PatternInterface.ExpandCollapse ? this : base.GetPatternCore(pattern);
    }
}
