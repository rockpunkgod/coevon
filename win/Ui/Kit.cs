using System.Numerics;
using ArchMap.Model;
using Microsoft.UI.Composition;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Hosting;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Animation;

namespace ArchMap.Ui;

/// <summary>Small builders shared by the pages. They use styles, so a live theme change needs no rebuild.</summary>
public static class Kit
{
    static string ToneName(string? tone) => tone switch
    {
        "accent" => "Accent", "success" => "Success", "warn" => "Warn", "danger" => "Danger", _ => "Neutral",
    };

    public static TextBlock Hint(string text, bool wrap = true, bool ui = false) => Res.Text(text, "HintTextStyle", wrap: wrap, ui: ui);
    public static TextBlock Strong(string text, bool wrap = true, bool ui = false) => Res.Text(text, "AppBodyStrongTextBlockStyle", wrap: wrap, ui: ui);
    public static TextBlock Tone(string? tone, string text, bool wrap = true) => Res.Text(text, "Tone" + ToneName(tone), wrap: wrap);

    public static double TextWidth(string text)
    {
        var label = Res.Text(text, wrap: false);
        label.Measure(new Windows.Foundation.Size(double.PositiveInfinity, double.PositiveInfinity));
        return Math.Ceiling(label.DesiredSize.Width);
    }

    public static TextBlock Selectable(TextBlock text) { text.IsTextSelectionEnabled = true; return text; }

    public static TextBlock Mono(string text, bool wrap = true) =>
        Selectable(Res.Text(text, "MonoTextStyle", wrap: wrap));

    public static RichTextBlock CodeBlock(bool wrap) => new()
    {
        FlowDirection = FlowDirection.LeftToRight, TextReadingOrder = TextReadingOrder.UseFlowDirection,
        TextAlignment = TextAlignment.Left, FontFamily = (FontFamily)Application.Current.Resources["MonoFont"],
        FontSize = 12, TextWrapping = wrap ? TextWrapping.Wrap : TextWrapping.NoWrap, IsTextSelectionEnabled = true,
    };

    public static void CodeLine(RichTextBlock block, string text, Brush? color = null)
    {
        var run = new Microsoft.UI.Xaml.Documents.Run { Text = text };
        if (color != null) run.Foreground = color;
        var line = new Microsoft.UI.Xaml.Documents.Paragraph { Margin = new Thickness(0) };
        line.Inlines.Add(run);
        block.Blocks.Add(line);
    }

    public static RichTextBlock Code(string text, bool wrap = true)
    {
        var block = CodeBlock(wrap);
        foreach (var line in text.Replace("\r\n", "\n").Replace('\r', '\n').Split('\n')) CodeLine(block, line);
        return block;
    }

    public static FontIcon Icon(string glyph, double size = 14) =>
        new() { Glyph = glyph, FontSize = size, MirroredWhenRightToLeft = Directional(glyph) };
    public static FontIcon QuietIcon(string glyph, double size = 14) =>
        new() { Glyph = glyph, Style = Res.Style("SecondaryIconStyle"), FontSize = size, MirroredWhenRightToLeft = Directional(glyph) };

    /// <summary>Back, forward and the chevrons point the way the language reads, so they turn round in Arabic.</summary>
    static bool Directional(string glyph) => glyph is "\uE724" or "" or "" or "" or "";

    /// <summary>A state shown in words as well as colour.</summary>
    public static Border Pill(string? tone, string text, string? tip = null)
    {
        var label = Tone(tone, text, wrap: false);
        var pill = new Border { Style = Res.Style("Pill" + ToneName(tone)), Child = label, HorizontalAlignment = HorizontalAlignment.Left };
        if (tip is { Length: > 0 })
        {
            ToolTipService.SetToolTip(pill, tip);
            // A border is not in the screen reader's tree; its text is, so the note goes there too.
            AutomationProperties.SetHelpText(label, tip);
        }
        return pill;
    }

    public static Border StatusPill(string? tone, string text)
    {
        var pill = Pill(tone, text);
        var label = (TextBlock)pill.Child;
        label.TextWrapping = TextWrapping.Wrap;
        label.MaxLines = 2;
        label.IsTextTrimmedChanged += (_, _) => ToolTipService.SetToolTip(pill, label.IsTextTrimmed ? text : null);
        return pill;
    }

    /// <summary>
    /// Who does a part: a quiet tag with the role's icon and name. Colour is kept for states, so roles are told apart by
    /// icon and word, the same way everywhere.
    /// </summary>
    public static Border Role(string label, string? tip = null)
    {
        var name = Tone("neutral", label, wrap: false);
        var icon = QuietIcon(RoleGlyph(label), 12);
        icon.VerticalAlignment = VerticalAlignment.Center;
        AutomationProperties.SetAccessibilityView(icon, Microsoft.UI.Xaml.Automation.Peers.AccessibilityView.Raw);
        var pill = new Border { Style = Res.Style("PillNeutral"), Child = Row(4, icon, name), HorizontalAlignment = HorizontalAlignment.Left };
        if (tip is { Length: > 0 })
        {
            ToolTipService.SetToolTip(pill, tip);
            AutomationProperties.SetHelpText(name, tip);
        }
        return pill;
    }

    /// <summary>Code for the back end, a brush for design and the front end, a person for the user, people for anyone else.</summary>
    public static string RoleGlyph(string label) =>
        label.Contains("后端") || label.Contains(Tr.T("role-word-backend"), StringComparison.OrdinalIgnoreCase) ? "\uE943"
        : label.Contains("前端") || label.Contains("设计") || label.Equals(Tr.T("role-name-frontend"), StringComparison.OrdinalIgnoreCase)
            || label.Equals(Tr.T("role-name-design"), StringComparison.OrdinalIgnoreCase) || label.Contains(Tr.T("role-word-design"), StringComparison.OrdinalIgnoreCase) ? "\uE771"
        : label.Contains("用户") || label == Tr.T("tasks-you") || label.Contains(Tr.T("role-word-user"), StringComparison.OrdinalIgnoreCase) ? "\uE77B" : "\uE716";

    /// <summary>
    /// How something works, asked for rather than always on the page: a short question that opens its answer. It takes the
    /// keyboard like any link, and a screen reader hears the answer with it.
    /// </summary>
    public static HyperlinkButton Explain(string question, string answer)
    {
        // The app's text style, so its Chinese never falls back to a Japanese font in the popup.
        var text = Res.Text(answer, "AppBodyTextBlockStyle");
        text.MaxWidth = 320;
        text.IsTextSelectionEnabled = true;
        var link = new HyperlinkButton { Content = question, Style = Res.Style("QuietLinkStyle"), HorizontalAlignment = HorizontalAlignment.Left };
        Microsoft.UI.Xaml.Controls.Primitives.FlyoutBase.SetAttachedFlyout(link, new Flyout { Content = text });
        link.Click += (_, _) => Microsoft.UI.Xaml.Controls.Primitives.FlyoutBase.ShowAttachedFlyout(link);
        AutomationProperties.SetHelpText(link, answer);
        return link;
    }

    public static Border Card(UIElement child) => new() { Style = Res.Style("CardStyle"), Child = child };
    public static Border Inset(UIElement child) => new() { Style = Res.Style("InsetStyle"), Child = child };

    public static StackPanel Column(double spacing, params UIElement?[] children) => Fill(new StackPanel { Spacing = spacing }, children);
    public static StackPanel Row(double spacing, params UIElement?[] children) =>
        Fill(new StackPanel { Orientation = Orientation.Horizontal, Spacing = spacing }, children);
    public static WrapPanel Wrap(params UIElement?[] children) => Fill(new WrapPanel { HorizontalSpacing = 8, VerticalSpacing = 8 }, children);

    public static T Fill<T>(T panel, params UIElement?[] children) where T : Panel
    {
        foreach (var child in children) if (child != null) panel.Children.Add(child);
        return panel;
    }

    /// <summary>Content that takes the space, with actions at the right edge.</summary>
    public static Grid Split(FrameworkElement main, FrameworkElement side, double spacing = 12)
    {
        var grid = new Grid { ColumnSpacing = spacing };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        Grid.SetColumn(side, 1);
        grid.Children.Add(main);
        grid.Children.Add(side);
        return grid;
    }

    public static object Label(string? glyph, string text) => glyph == null ? text :
        Row(8, Icon(glyph), new TextBlock { Text = text, VerticalAlignment = VerticalAlignment.Center });

    /// <summary>Says a button's words again, in another language: its label, its name and its tooltip.</summary>
    public static void Say(Button b, string? glyph, string text, string? tip = null)
    {
        b.Content = Label(glyph, text);
        AutomationProperties.SetName(b, text);
        if (tip != null) ToolTipService.SetToolTip(b, tip);
    }

    /// <summary>Names an element for screen readers and shows the same words as its tooltip.</summary>
    public static void Name(FrameworkElement e, string name)
    {
        AutomationProperties.SetName(e, name);
        ToolTipService.SetToolTip(e, name);
    }

    static Button Make(string style, string? glyph, string text, string? tip)
    {
        var b = new Button { Content = Label(glyph, text), Style = Res.Style(style) };
        AutomationProperties.SetName(b, text);
        if (tip != null) ToolTipService.SetToolTip(b, tip);
        return b;
    }

    static Button Make(string style, string? glyph, string text, Action act, string? tip)
    {
        var b = Make(style, glyph, text, tip);
        b.Click += (_, _) => act();
        return b;
    }

    /// <summary>An action that waits for the host: the button shows it is working and says so when it did not go through.</summary>
    static Button Make(string style, string? glyph, string text, Func<Task<bool>> act, string? tip)
    {
        var b = Make(style, glyph, text, tip);
        b.Click += async (_, _) =>
        {
            // An unexpected failure is reported like any other window error instead of ending the program.
            try { await Working(b, text, act); }
            catch (Exception e) { App.Problem(e); }
        };
        return b;
    }

    static readonly HashSet<Button> working = [];

    /// <summary>
    /// Runs an action that waits for something else. A second click while it runs does nothing. After 150 ms the button shows a
    /// spinner; it stays enabled, so keyboard focus stays on it. When the action reports failure the button gives a short shake;
    /// the reason itself is shown where messages always are.
    /// </summary>
    public static async Task Working(Button b, string text, Func<Task<bool>> act)
    {
        if (!working.Add(b)) return;
        var content = b.Content;
        var timer = b.DispatcherQueue.CreateTimer();
        timer.Interval = TimeSpan.FromMilliseconds(150);
        timer.IsRepeating = false;
        timer.Tick += (_, _) =>
        {
            if (!working.Contains(b)) return;
            // With motion reduced the button says it is working without spinning.
            UIElement sign = Motion.Enabled
                ? new ProgressRing { IsActive = true, Width = 14, Height = 14, VerticalAlignment = VerticalAlignment.Center }
                : QuietIcon("\uE916");
            b.Content = Row(8, sign, new TextBlock { Text = text + (Motion.Enabled ? "" : "…"), VerticalAlignment = VerticalAlignment.Center });
            AutomationProperties.SetItemStatus(b, Tr.T("kit-working"));
        };
        timer.Start();
        var ok = false;
        try { ok = await act(); }
        finally
        {
            timer.Stop();
            working.Remove(b);
            b.Content = content;
            AutomationProperties.SetItemStatus(b, "");
        }
        if (!ok) Moves.Shake(b);
    }

    /// <summary>The main action on a page. At most one or two are visible at a time.</summary>
    public static Button Primary(string? glyph, string text, Action act, string? tip = null) => Make("AccentButtonStyle", glyph, text, act, tip);
    public static Button Secondary(string? glyph, string text, Action act, string? tip = null) => Make("DefaultButtonStyle", glyph, text, act, tip);
    public static Button Ghost(string? glyph, string text, Action act, string? tip = null) => Make("GhostButtonStyle", glyph, text, act, tip);
    public static Button Primary(string? glyph, string text, Func<Task<bool>> act, string? tip = null) => Make("AccentButtonStyle", glyph, text, act, tip);
    public static Button Secondary(string? glyph, string text, Func<Task<bool>> act, string? tip = null) => Make("DefaultButtonStyle", glyph, text, act, tip);
    public static Button Ghost(string? glyph, string text, Func<Task<bool>> act, string? tip = null) => Make("GhostButtonStyle", glyph, text, act, tip);

    /// <summary>Says something to a screen reader without moving focus, for results that only appear on screen.</summary>
    public static void Announce(UIElement anchor, string text)
    {
        if (string.IsNullOrWhiteSpace(text)) return;
        try
        {
            var peer = Microsoft.UI.Xaml.Automation.Peers.FrameworkElementAutomationPeer.FromElement(anchor)
                ?? Microsoft.UI.Xaml.Automation.Peers.FrameworkElementAutomationPeer.CreatePeerForElement(anchor);
            peer?.RaiseNotificationEvent(Microsoft.UI.Xaml.Automation.Peers.AutomationNotificationKind.ActionCompleted,
                Microsoft.UI.Xaml.Automation.Peers.AutomationNotificationProcessing.ImportantMostRecent, text, "archmap");
        }
        catch (Exception) { }
    }

    /// <summary>An icon alone still has a name, shown as its tooltip and read by screen readers.</summary>
    public static Button IconButton(string glyph, string name, Action act)
    {
        var b = new Button { Content = Icon(glyph), Style = Res.Style("GhostButtonStyle"), MinWidth = 32, Padding = new Thickness(8) };
        AutomationProperties.SetName(b, name);
        ToolTipService.SetToolTip(b, name);
        b.Click += (_, _) => act();
        return b;
    }

    /// <summary>A disabled button must say why, and disabled controls show no tooltip, so the reason sits beside it.</summary>
    public static FrameworkElement Blocked(Button button, string? reason)
    {
        button.IsEnabled = reason == null;
        if (reason == null) return button;
        AutomationProperties.SetHelpText(button, reason);
        var why = Hint(reason);
        why.VerticalAlignment = VerticalAlignment.Center;
        why.MaxWidth = 360;
        return Row(8, button, why);
    }

    /// <param name="compact">For a flyout: the same parts one step smaller, so a short list's empty state is not a page.</param>
    public static StackPanel Empty(string glyph, string title, string text, Button? action = null, bool compact = false)
    {
        var heading = Res.Text(title, compact ? "AppBodyStrongTextBlockStyle" : "AppSubtitleTextBlockStyle");
        var body = Res.Text(text, compact ? "HintTextStyle" : "SecondaryTextStyle");
        heading.TextAlignment = body.TextAlignment = TextAlignment.Center;
        // One empty state everywhere: the icon of the page it stands in, a title, a sentence, and at most one thing to do.
        var icon = QuietIcon(glyph, compact ? 20 : 32);
        var panel = Column(compact ? 4 : 12, icon, heading, body, action);
        if (compact) icon.Margin = new Thickness(0, 0, 0, 4);
        panel.HorizontalAlignment = HorizontalAlignment.Center;
        panel.VerticalAlignment = VerticalAlignment.Center;
        panel.MaxWidth = 420;
        panel.Margin = new Thickness(compact ? 12 : 24);
        if (action != null)
        {
            action.HorizontalAlignment = HorizontalAlignment.Center;
            action.Margin = new Thickness(0, 12, 0, 0);
        }
        return panel;
    }

    public static ScrollViewer Scroll(UIElement content, Thickness? padding = null) => new()
    {
        Content = content, HorizontalScrollMode = ScrollMode.Disabled, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
        VerticalScrollBarVisibility = ScrollBarVisibility.Auto, Padding = padding ?? new Thickness(0),
    };

    /// <summary>Long text stays reachable but closed, and is only laid out when opened.</summary>
    public static Expander Disclosure(string title, Func<UIElement> content)
    {
        var e = new Expander
        {
            Header = title, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch,
        };
        e.Expanding += (_, _) => e.Content ??= content();
        return e;
    }

    /// <summary>Runs an action from a dialog's first button and leaves the dialog open.</summary>
    public static ContentDialog OnPrimary(this ContentDialog dialog, Action act)
    {
        dialog.PrimaryButtonClick += (_, e) => { e.Cancel = true; act(); };
        return dialog;
    }

    /// <summary>Content outside the window's own tree, such as a dialog, does not inherit its language.</summary>
    public const string Language = "zh-CN";

    public static string Clock(TimeSpan t) => t.TotalHours >= 1 ? $"{(int)t.TotalHours}:{t.Minutes:00}:{t.Seconds:00}" : $"{t.Minutes:00}:{t.Seconds:00}";
    public static string Since(long startedAt)
    {
        var t = DateTimeOffset.UtcNow - DateTimeOffset.FromUnixTimeMilliseconds(startedAt);
        return Clock(t < TimeSpan.Zero ? TimeSpan.Zero : t);
    }

    public static string Provider(string? id) => id switch
    {
        "codex" => "Codex", "claude" => "Claude", "gemini" => "Gemini", "manual" => Tr.T("kit-by-hand"), null or "" => "", _ => id,
    };

    /// <summary>A reasoning effort in one short word. The agents' own names stay in the accessible names and the frozen record.</summary>
    public static string EffortName(string? effort) => effort switch
    {
        null or "" => Tr.T("tasks-default-effort"), "minimal" => Tr.T("effort-minimal"), "low" => Tr.T("effort-low"), "medium" => Tr.T("effort-medium"), "high" => Tr.T("effort-high"), "xhigh" => Tr.T("effort-xhigh"), "max" => Tr.T("effort-max"), _ => effort,
    };

    /// <summary>An agent with the model it runs, the way the division names it: "Codex gpt-6.2-astra". The person is "you", in the interface language.</summary>
    public static string AgentModel(string? provider, string? model) => provider switch
    {
        null or "" => "",
        "manual" or "human" or "user" => Tr.T("tasks-you"),
        _ => string.IsNullOrWhiteSpace(model) ? Provider(provider) : $"{Provider(provider)} {model.Trim()}",
    };

    /// <summary>
    /// One role's share of the work, by job and model: who does it and who accepts it, as in "Codex gpt-6.2-astra 实施，总设计、前端
    /// （Claude claude-opus-5-5）验收" or "…实施，你验收". An old task that left acceptance open names only who does it.
    /// </summary>
    public static string Duty(string doer, string? reviewerJob, string checker, bool isolate = true)
    {
        string Data(string value) => isolate ? Tr.Data(value) : value;
        var you = Tr.T("tasks-you");
        var parts = new List<string>();
        if (doer.Length > 0) parts.Add(doer == you ? Tr.T("kit-you-implement") : Tr.T("kit-implements", ("who", Data(doer))));
        if (checker.Length > 0)
            parts.Add(checker != you && reviewerJob is { Length: > 0 } job && job != you ? Tr.T("kit-job-reviews", ("job", Data(job)), ("checker", Data(checker)))
                : checker == you ? Tr.T("kit-you-review") : Tr.T("kit-reviews", ("who", Data(checker))));
        return string.Join(Tr.T("kit-duty-sep"), parts);
    }

    /// <summary>The host names an icon by meaning; this maps it to Segoe Fluent Icons.</summary>
    public static string Glyph(string name) => name switch
    {
        "command" => "\uE756", "edit" => "\uE70F", "gear" => "\uE713", "search" => "\uE721", "pulse" => "\uE9D9",
        "blocked" => "\uE733", "shield" => "\uEA18", "test" => "\uE9D5", "play" => "\uE768", "diff" => "\uE8A5",
        "delivery" => "\uE7B8", "check" => "\uE73E", "return" => "\uE7A7", "alert" => "\uE7BA", "stop" => "\uE71A",
        "handoff" => "\uE8AB", "link" => "\uE71B", "info" => "\uE946", "chat" => "\uE8BD", "history" => "\uE81C",
        "user" => "\uE77B", _ => "\uE915",
    };
}

/// <summary>
/// Rebuilds only rows whose content changed, so focus, scroll position and typed text survive an update. Rows stack in one
/// column, or fill several when there is room.
/// </summary>
public sealed partial class KeyedStack : Panel
{
    const double ColumnWidth = 480;
    readonly Dictionary<string, (string Version, UIElement Row)> rows = [];
    readonly double spacing;
    readonly bool animate;

    public int Columns { get; set; } = 1;

    /// <summary>Rows in order, each as tall as its tallest item, so cards side by side end on one line.</summary>
    public bool EvenRows { get; set; }

    public KeyedStack(double spacing = 8, bool animate = true)
    {
        this.spacing = spacing;
        this.animate = animate;
    }

    /// <summary>The system's transitions follow the same motion choice as everything else.</summary>
    void FollowMotion()
    {
        var on = animate && Motion.Enabled;
        if (on == ChildrenTransitions is { Count: > 0 }) return;
        ChildrenTransitions = on ? [new AddDeleteThemeTransition(), new RepositionThemeTransition { IsStaggeringEnabled = false }] : null;
    }

    int ColumnsFor(double width) =>
        double.IsInfinity(width) ? 1 : Math.Clamp((int)((width + spacing) / (ColumnWidth + spacing)), 1, Math.Max(1, Math.Min(Columns, Children.Count)));

    /// <summary>Each row goes to the shortest column so far. Measuring and arranging make the same choice.</summary>
    double Place(double width, Action<UIElement, Windows.Foundation.Rect>? arrange)
    {
        var columns = ColumnsFor(width);
        var each = double.IsInfinity(width) ? width : (width - spacing * (columns - 1)) / columns;
        if (EvenRows && columns > 1) return PlaceRows(columns, each, arrange);
        var heights = new double[columns];
        foreach (var child in Children)
        {
            if (arrange == null) child.Measure(new Windows.Foundation.Size(each, double.PositiveInfinity));
            var at = Array.IndexOf(heights, heights.Min());
            var part = FoldPart(child);
            var gap = heights[at] > 0 ? spacing * part : 0;
            var y = heights[at] + gap;
            var shown = child.DesiredSize.Height * part;
            if (arrange != null)
            {
                arrange(child, new Windows.Foundation.Rect(at * (each + spacing), y, each, child.DesiredSize.Height));
                if (folding.ContainsKey(child)) child.Clip = new RectangleGeometry { Rect = new Windows.Foundation.Rect(0, 0, each, shown) };
            }
            heights[at] = y + shown;
        }
        return heights.Max();
    }

    double PlaceRows(int columns, double each, Action<UIElement, Windows.Foundation.Rect>? arrange)
    {
        var children = Children.ToList();
        double y = 0;
        for (var start = 0; start < children.Count; start += columns)
        {
            var row = children.Skip(start).Take(columns).ToList();
            if (arrange == null) foreach (var child in row) child.Measure(new Windows.Foundation.Size(each, double.PositiveInfinity));
            var height = row.Max(child => child.DesiredSize.Height);
            if (start > 0) y += spacing;
            if (arrange != null)
                for (var k = 0; k < row.Count; k++) arrange(row[k], new Windows.Foundation.Rect(k * (each + spacing), y, each, height));
            y += height;
        }
        return y;
    }

    protected override Windows.Foundation.Size MeasureOverride(Windows.Foundation.Size available)
    {
        var height = Place(available.Width, null);
        var width = Children.Count == 0 ? 0 : Children.Max(c => c.DesiredSize.Width);
        return new Windows.Foundation.Size(double.IsInfinity(available.Width) ? width : available.Width, height);
    }

    protected override Windows.Foundation.Size ArrangeOverride(Windows.Foundation.Size final)
    {
        Place(final.Width, (child, rect) => child.Arrange(rect));
        return final;
    }

    public void Show(IEnumerable<(string Key, string Version, Func<UIElement> Build)> items)
    {
        FollowMotion();
        EndFold();
        var wanted = new List<UIElement>();
        var keep = new HashSet<string>();
        var added = new List<UIElement>();
        var changed = new List<(string Key, UIElement Row)>();
        foreach (var (key, version, build) in items)
        {
            keep.Add(key);
            if (!rows.TryGetValue(key, out var row) || row.Version != version)
            {
                var old = row.Row;
                var index = old == null ? -1 : Children.IndexOf(old);
                row = (version, build());
                rows[key] = row;
                if (index >= 0) { Children[index] = row.Row; changed.Add((key, row.Row)); }
                else added.Add(row.Row);
            }
            wanted.Add(row.Row);
        }
        if (HighlightWhen is { } lights && IsLoaded)
            foreach (var (key, row) in changed)
                if (lights(key) && row is FrameworkElement fe) Moves.WhenShown(fe, () => Moves.Changed(fe));
        var fold = Folds && Motion.Enabled && IsLoaded;
        // Replacing one row with another happens at once, so nobody waits for the old one to close.
        if (fold && added.Count == 0)
            foreach (var (key, row) in rows)
                if (!keep.Contains(key) && Children.Contains(row.Row)) folding[row.Row] = false;
        var at = 0;
        foreach (var row in wanted)
        {
            while (at < Children.Count && folding.ContainsKey(Children[at])) at++;
            if (at < Children.Count && Children[at] == row) { at++; continue; }
            var now = Children.IndexOf(row);
            if (now >= 0)
            {
                Children.RemoveAt(now);
                if (now < at) at--;
            }
            Children.Insert(at++, row);
        }
        for (var i = Children.Count - 1; i >= 0; i--)
            if (!wanted.Contains(Children[i]) && !folding.ContainsKey(Children[i])) Children.RemoveAt(i);
        foreach (var key in rows.Keys.Where(key => !keep.Contains(key)).ToList()) rows.Remove(key);
        if (fold) foreach (var row in added) folding[row] = true;
        if (folding.Count > 0) StartFold();
    }

    /// <summary>
    /// Which rows light up once when their content changed. Only rows that change because something happened, never rows
    /// that are rebuilt for being selected or that tick every second.
    /// </summary>
    public Func<string, bool>? HighlightWhen { get; init; }

    // ------------------------------------------------------------------ opening and closing

    /// <summary>Rows grow when they are added and shrink when they are removed, unless motion is reduced.</summary>
    public bool Folds { get; init; }

    const double FoldSeconds = 0.17;
    // True while a row opens, false while it closes.
    readonly Dictionary<UIElement, bool> folding = [];
    long foldStart;
    bool foldRunning;

    double FoldPart(UIElement row)
    {
        if (!folding.TryGetValue(row, out var opening)) return 1;
        var done = Motion.Decelerate(System.Diagnostics.Stopwatch.GetElapsedTime(foldStart).TotalSeconds / FoldSeconds);
        return opening ? done : 1 - done;
    }

    void StartFold()
    {
        foldStart = System.Diagnostics.Stopwatch.GetTimestamp();
        // A closing row can no longer be used or read out.
        foreach (var (row, opening) in folding)
            if (!opening)
            {
                row.IsHitTestVisible = false;
                AutomationProperties.SetAccessibilityView(row, Microsoft.UI.Xaml.Automation.Peers.AccessibilityView.Raw);
            }
        if (!foldRunning) CompositionTarget.Rendering += OnFold;
        foldRunning = true;
        InvalidateMeasure();
    }

    void OnFold(object? sender, object e)
    {
        if (System.Diagnostics.Stopwatch.GetElapsedTime(foldStart).TotalSeconds >= FoldSeconds || !IsLoaded) EndFold();
        else InvalidateMeasure();
    }

    /// <summary>Leaves every row in its final state. Nothing keeps running afterwards.</summary>
    void EndFold()
    {
        if (foldRunning) CompositionTarget.Rendering -= OnFold;
        foldRunning = false;
        if (folding.Count == 0) return;
        foreach (var (row, opening) in folding)
            if (opening) row.Clip = null;
            else Children.Remove(row);
        folding.Clear();
        InvalidateMeasure();
    }

    public void Clear() { EndFold(); Children.Clear(); rows.Clear(); }

    /// <summary>The text that decides whether a row must be rebuilt.</summary>
    public static string Version(params object?[] parts) => System.Text.Json.JsonSerializer.Serialize(parts, HostClient.Json);
}

/// <summary>Entrance and exit motion on the compositor. Nothing runs once it settles or when Windows animations are off.</summary>
public static class Moves
{
    public static CompositionEasingFunction Ease(Compositor c) => c.CreateCubicBezierEasingFunction(new Vector2(0.1f, 0.9f), new Vector2(0.2f, 1f));

    public static void Enter(UIElement element, float x = 0, float y = 0, int milliseconds = 200)
    {
        var visual = ElementCompositionPreview.GetElementVisual(element);
        if (!Motion.Enabled) { visual.Opacity = 1; return; }
        ElementCompositionPreview.SetIsTranslationEnabled(element, true);
        var c = visual.Compositor;
        var slide = c.CreateVector3KeyFrameAnimation();
        slide.InsertKeyFrame(0, new Vector3(x, y, 0));
        slide.InsertKeyFrame(1, Vector3.Zero, Ease(c));
        slide.Duration = TimeSpan.FromMilliseconds(milliseconds);
        var fade = c.CreateScalarKeyFrameAnimation();
        fade.InsertKeyFrame(0, 0);
        fade.InsertKeyFrame(1, 1, Ease(c));
        fade.Duration = TimeSpan.FromMilliseconds(Math.Min(milliseconds, 167));
        visual.StartAnimation("Translation", slide);
        visual.StartAnimation("Opacity", fade);
        Os.Settle(element, visual, milliseconds);
    }

    /// <summary>A short sideways shake: the action did not go through.</summary>
    public static void Shake(UIElement element)
    {
        if (!Motion.Enabled) return;
        ElementCompositionPreview.SetIsTranslationEnabled(element, true);
        var visual = ElementCompositionPreview.GetElementVisual(element);
        var c = visual.Compositor;
        var shake = c.CreateVector3KeyFrameAnimation();
        float[] at = [0, -6, 6, -4, 4, -2, 0];
        for (var i = 0; i < at.Length; i++) shake.InsertKeyFrame(i / (float)(at.Length - 1), new Vector3(at[i], 0, 0));
        shake.Duration = TimeSpan.FromSeconds(Motion.Page);
        visual.StartAnimation("Translation", shake);
    }

    // A card that is lit, and what it looked like before. Lighting it again while lit only restarts the timer.
    static readonly System.Runtime.CompilerServices.ConditionalWeakTable<Border, Lit> lit = new();

    sealed class Lit
    {
        public object Own = DependencyProperty.UnsetValue;
        public Microsoft.UI.Dispatching.DispatcherQueueTimer? Timer;
    }

    /// <summary>
    /// Something already on screen now says something else: it fades back in, and a card's background lights up once in the
    /// window's own theme and returns to normal, so the eye finds what changed. Nothing is left running or changed afterwards.
    /// </summary>
    public static void Changed(UIElement element)
    {
        if (!Motion.Enabled) return;
        var visual = ElementCompositionPreview.GetElementVisual(element);
        var c = visual.Compositor;
        var fade = c.CreateScalarKeyFrameAnimation();
        fade.InsertKeyFrame(0, 0.35f);
        fade.InsertKeyFrame(1, 1, Ease(c));
        fade.Duration = TimeSpan.FromSeconds(Motion.Slow);
        visual.StartAnimation("Opacity", fade);
        if (element is not Border border) return;
        var state = lit.GetValue(border, _ => new Lit());
        if (state.Timer == null)
        {
            state.Own = border.ReadLocalValue(Border.BackgroundProperty);
            border.BackgroundTransition = new BrushTransition { Duration = TimeSpan.FromSeconds(Motion.Slow) };
            border.Background = new SolidColorBrush(Palette.For(border.ActualTheme).AccentFaint);
            state.Timer = border.DispatcherQueue.CreateTimer();
            state.Timer.Interval = TimeSpan.FromMilliseconds(700);
            state.Timer.IsRepeating = false;
            state.Timer.Tick += (_, _) => Unlight(border);
            border.Unloaded += OnUnloaded;
        }
        state.Timer.Stop();
        state.Timer.Start();
    }

    static void OnUnloaded(object sender, RoutedEventArgs e) => Unlight((Border)sender, at: true);

    /// <summary>Puts the card back as it was. Gone from the screen, it goes back at once, without a transition.</summary>
    static void Unlight(Border border, bool at = false)
    {
        border.Unloaded -= OnUnloaded;
        if (!lit.TryGetValue(border, out var state)) return;
        state.Timer?.Stop();
        lit.Remove(border);
        if (at) border.BackgroundTransition = null;
        if (state.Own == DependencyProperty.UnsetValue) border.ClearValue(Border.BackgroundProperty);
        else border.SetValue(Border.BackgroundProperty, state.Own);
        if (!at)
        {
            var off = border.DispatcherQueue.CreateTimer();
            off.Interval = TimeSpan.FromSeconds(Motion.Slow + 0.05);
            off.IsRepeating = false;
            off.Tick += (_, _) => { off.Stop(); if (!lit.TryGetValue(border, out _)) border.BackgroundTransition = null; };
            off.Start();
        }
    }

    // Weak, so a badge that never gets a size is not kept alive by waiting for one.
    static readonly System.Runtime.CompilerServices.ConditionalWeakTable<FrameworkElement, object> waitingToPulse = new();

    /// <summary>A count went up: the badge grows a little and settles. A badge that just appeared waits for its size.</summary>
    public static void Pulse(FrameworkElement element)
    {
        if (!Motion.Enabled) return;
        if (element.ActualWidth <= 0)
        {
            // One pulse waits for the badge's size, however many times the count went up before it was laid out.
            if (waitingToPulse.TryGetValue(element, out _)) return;
            waitingToPulse.Add(element, element);
            void Sized(object sender, SizeChangedEventArgs e)
            {
                element.SizeChanged -= Sized;
                waitingToPulse.Remove(element);
                if (e.NewSize.Width > 0) Pulse(element);
            }
            element.SizeChanged += Sized;
            return;
        }
        var visual = ElementCompositionPreview.GetElementVisual(element);
        visual.CenterPoint = new Vector3((float)element.ActualWidth / 2, (float)element.ActualHeight / 2, 0);
        var c = visual.Compositor;
        var grow = c.CreateVector3KeyFrameAnimation();
        grow.InsertKeyFrame(0, Vector3.One);
        grow.InsertKeyFrame(0.4f, new Vector3(1.3f, 1.3f, 1), Ease(c));
        grow.InsertKeyFrame(1, Vector3.One, Ease(c));
        grow.Duration = TimeSpan.FromSeconds(Motion.Page);
        visual.StartAnimation("Scale", grow);
    }

    /// <summary>Runs once, the first time an element is on screen, and only if the screen is already showing.</summary>
    public static void WhenShown(FrameworkElement element, Action act)
    {
        if (element.IsLoaded) { act(); return; }
        void Once(object sender, RoutedEventArgs e)
        {
            element.Loaded -= Once;
            act();
        }
        element.Loaded += Once;
    }
}