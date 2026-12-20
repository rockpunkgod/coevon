using System.Text.Json;
using System.Text.Json.Nodes;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;
using Windows.System;

namespace ArchMap.Views;

/// <summary>
/// Below the map: what is inside a step, a stage, a file or an interface, and around any function: what calls it and what it
/// calls. The host works out each layer, folded and capped; this page lays it out, draws the calls under the cards, and
/// keeps the path the person took. Every card is a button, so the keyboard and a screen reader reach each function.
/// </summary>
public sealed partial class DrillView : UserControl
{
    // Three columns fit beside the side pane at full size: text is never shrunk below its floor to fit.
    const double CardW = 200, CardH = 60, GapX = 48, GapY = 12, Pad = 32, GroupH = 28;

    readonly IShell shell;
    readonly BreadcrumbBar crumbs = new();
    readonly Canvas lines = new() { IsHitTestVisible = false };
    // A running task's function breathes, as its step does on the map.
    readonly Halo halo = new();
    readonly List<(string Id, Button Card)> working = [];
    int uncommitted;
    // The place on screen, so new change marks redraw it without moving the view or the keyboard.
    string place = "";
    readonly Canvas cards = new() { XYFocusKeyboardNavigation = XYFocusKeyboardNavigationMode.Enabled, TabFocusNavigation = KeyboardNavigationMode.Local };
    readonly Grid surface = new();
    readonly ScrollViewer scroll;
    readonly Border state = new() { HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center };
    readonly TextBlock legend = Kit.Hint(Tr.T("drill-lines-are-calls-worked"), wrap: true);
    string? shown;
    double width, height;

    /// <summary>What the page's subtitle says about the layer on screen.</summary>
    public string Summary { get; private set; } = "";
    /// <summary>The layer on screen, for the side pane; nothing while reading or after a problem.</summary>
    public JsonElement? Layer { get; private set; }

    public DrillView(IShell shell)
    {
        this.shell = shell;
        crumbs.ItemClicked += (_, e) => shell.DrillTo(e.Index);
        Tr.Keep(() => AutomationProperties.SetName(crumbs, Tr.T("drill-where-you-are")));
        RegisterPropertyChangedCallback(VisibilityProperty, (_, _) => halo.Pause(Visibility != Visibility.Visible));
        surface.Children.Add(lines);
        surface.Children.Add(cards);
        surface.Children.Add(halo);
        scroll = new ScrollViewer
        {
            Content = surface, HorizontalScrollMode = ScrollMode.Auto, VerticalScrollMode = ScrollMode.Auto,
            HorizontalScrollBarVisibility = ScrollBarVisibility.Auto, VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
            ZoomMode = ZoomMode.Enabled, MinZoomFactor = 0.4f, MaxZoomFactor = 2f,
            // The layer reads left to right in every language, like the map; the path above it turns round in Arabic.
            FlowDirection = FlowDirection.LeftToRight,
        };
        crumbs.Margin = new Thickness(16, 8, 16, 0);
        legend.Margin = new Thickness(16, 0, 16, 12);
        var grid = new Grid();
        grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
        grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        Grid.SetRow(scroll, 1);
        Grid.SetRow(state, 1);
        Grid.SetRow(legend, 2);
        Kit.Fill(grid, crumbs, scroll, state, legend);
        Content = grid;
        KeyDown += OnKey;
    }

    void OnKey(object sender, KeyRoutedEventArgs e)
    {
        var alt = Microsoft.UI.Input.InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Menu).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);
        if (e.Key == VirtualKey.Escape || e.Key == VirtualKey.Back || (alt && e.Key == VirtualKey.Left))
        {
            shell.DrillUp();
            e.Handled = true;
        }
    }

    // ------------------------------------------------------------------ state

    static string Str(JsonElement e, string name) => e.ValueKind == JsonValueKind.Object && e.TryGetProperty(name, out var v) && v.ValueKind == JsonValueKind.String ? v.GetString() ?? "" : "";
    static int Int(JsonElement e, string name) => e.ValueKind == JsonValueKind.Object && e.TryGetProperty(name, out var v) && v.ValueKind == JsonValueKind.Number ? v.GetInt32() : 0;
    static IEnumerable<JsonElement> List(JsonElement e, string name) =>
        e.ValueKind == JsonValueKind.Object && e.TryGetProperty(name, out var v) && v.ValueKind == JsonValueKind.Array ? v.EnumerateArray() : [];
    static bool Has(JsonElement e, string name) => e.ValueKind == JsonValueKind.Object && e.TryGetProperty(name, out var v) && v.ValueKind != JsonValueKind.Null;

    /// <summary>The labels of the path, after the map itself.</summary>
    public IReadOnlyList<string> Path { get; private set; } = [];

    public void Show(JsonElement drill)
    {
        if (drill.ValueKind != JsonValueKind.Object) return;
        Path = List(drill, "path").Select(p => Str(p, "label")).ToList();
        var items = new List<string> { Tr.T("nav-graph") };
        items.AddRange(Path);
        crumbs.ItemsSource = items;
        var key = drill.GetRawText();
        if (key == shown) return;
        shown = key;
        var status = Str(drill, "state");
        if (Has(drill, "layer"))
        {
            var layer = drill.GetProperty("layer");
            Layer = layer;
            state.Child = null;
            state.Visibility = Visibility.Collapsed;
            scroll.Visibility = legend.Visibility = Visibility.Visible;
            Render(layer);
            // A newer index may be on its way; what is shown stays until it is.
            if (status == "reading") Summary += Tr.T("drill-reading-code-again");
            return;
        }
        Layer = null;
        place = "";
        cards.Children.Clear();
        lines.Children.Clear();
        working.Clear();
        halo.Show([], Palette.For(ActualTheme).Accent);
        scroll.Visibility = legend.Visibility = Visibility.Collapsed;
        state.Visibility = Visibility.Visible;
        if (Str(drill, "problem") is { Length: > 0 } problem)
        {
            Summary = Tr.T("drill-couldn-t-read-level");
            var retry = Kit.Primary("\uE72C", Tr.T("drill-try-again"), () => shell.Ask("drillRetry"));
            state.Child = Kit.Empty("\uE783", Tr.T("drill-couldn-t-read-level"), problem, status == "failed" ? retry : null);
        }
        else
        {
            Summary = Tr.T("drill-reading-code");
            var ring = new ProgressRing { IsActive = true, Width = 32, Height = 32 };
            var panel = Kit.Column(12, ring, Kit.Strong(Tr.T("changes-reading")), Kit.Hint(Tr.T("drill-first-time-takes-few")));
            foreach (var child in panel.Children.OfType<FrameworkElement>()) child.HorizontalAlignment = HorizontalAlignment.Center;
            state.Child = panel;
        }
    }

    // ------------------------------------------------------------------ cards

    /// <summary>"B3 · orders.py:12": where a function is on the map and in the code.</summary>
    static string Where(JsonElement f)
    {
        var file = Str(f, "file");
        var name = file.Contains('/') ? file[(file.LastIndexOf('/') + 1)..] : file;
        var steps = List(f, "steps").Select(s => s.GetString()).Where(s => !string.IsNullOrEmpty(s)).ToList();
        var at = $"{name}:{Int(f, "line")}";
        return steps.Count > 0 ? Tr.T("drill-text", ("join", string.Join(Tr.T("list-sep"), steps)), ("at", at)) : at;
    }

    static JsonObject Target(JsonElement f) => new()
    {
        ["kind"] = "function", ["file"] = Str(f, "file"), ["name"] = Str(f, "name"), ["line"] = Int(f, "line"),
    };

    Button Card(string title, string sub, string name, string? tip, Action? open, bool center = false, string? detail = null)
    {
        var head = Kit.Strong(title, wrap: false);
        head.TextTrimming = TextTrimming.CharacterEllipsis;
        var below = Kit.Hint(sub, wrap: false);
        below.TextTrimming = TextTrimming.CharacterEllipsis;
        var content = Kit.Column(4, head, below);
        var cardHeight = CardH;
        if (detail != null)
        {
            content.Children.Add(Kit.Hint(detail, wrap: true));
            content.Measure(new Size(CardW - 28, double.PositiveInfinity));
            cardHeight = Math.Max(CardH, Math.Ceiling(content.DesiredSize.Height) + 20);
        }
        var b = new Button
        {
            Content = content, Width = CardW, Height = cardHeight, Padding = new Thickness(12, 8, 12, 8),
            HorizontalContentAlignment = HorizontalAlignment.Left, VerticalContentAlignment = VerticalAlignment.Center,
            CornerRadius = new CornerRadius(8),
        };
        if (center)
        {
            b.BorderBrush = Res.Brush("AccentFillColorDefaultBrush", ActualTheme);
            b.BorderThickness = new Thickness(2);
        }
        AutomationProperties.SetName(b, name);
        b.Tag = name;
        if (tip is { Length: > 0 }) ToolTipService.SetToolTip(b, tip);
        if (open != null) b.Click += (_, _) => open();
        else b.IsTabStop = center;
        return b;
    }

    /// <summary>What is being changed in a function, said in words: a running task, or changes not yet committed.</summary>
    static string Changed(JsonElement f) => Str(f, "changed") switch
    {
        "task" => Tr.T("drill-agent-changing"),
        "work" => Tr.T("group-dirty"),
        _ => "",
    };

    Button Function(JsonElement f, bool center = false, string? handoff = null)
    {
        var shortName = Str(f, "short");
        var where = Where(f);
        var changed = Changed(f);
        var modules = string.Join(Tr.T("list-sep"), List(f, "modules").Select(m => shell.Data?.ModById.GetValueOrDefault(m.GetString() ?? "")?.Name).Where(n => n != null));
        var name = Tr.T("drill-function", ("shortName", shortName), ("where", where)) + (changed.Length > 0 ? Tr.T("drill-text-2", ("changed", changed)) : "");
        var tip = Tr.T("drill-lines", ("str", Str(f, "name")), ("str2", Str(f, "file")), ("int", Int(f, "line")), ("int2", Int(f, "endLine"))) +
            (modules.Length > 0 ? Tr.T("drill-uses-interfaces", ("modules", modules)) : "") + (changed.Length > 0 ? $"\n{changed}" : "");
        string? detail = null;
        if (handoff != null)
        {
            detail = FunctionRelations.Detail(f, compact: true);
            var full = FunctionRelations.Detail(f);
            name += $" · {Tr.T(handoff)} · {full}";
            tip += $"\n{where}\n{full}";
        }
        else if (!center) name += Tr.T("drill-enter-see-what-calls");
        var card = Card(shortName, where, name, tip, center ? null : () => shell.DrillInto(Target(f)), center, detail);
        card.Tag = $"{Str(f, "file")}:{Int(f, "line")}{handoff}";
        // Changes not yet committed have the colour the map uses for changed steps; a running task breathes.
        if (Str(f, "changed") == "work" && !center)
        {
            card.BorderBrush = Res.Brush("SystemFillColorSuccessBrush", ActualTheme);
            card.BorderThickness = new Thickness(1.5);
            uncommitted++;
        }
        if (Str(f, "changed") == "task") working.Add(($"{Str(f, "file")}:{Int(f, "line")}:{working.Count}", card));
        return card;
    }

    /// <summary>A small button that stands for several functions; it opens a list of them to choose from.</summary>
    Button Folded(string text, string name, IReadOnlyList<JsonElement> functions, string? handoff = null)
    {
        var b = Kit.Ghost("\uE712", text, () => { }, name);
        var list = Kit.Column(4);
        var flyout = new Flyout { Content = Kit.Scroll(list, new Thickness(0, 0, 12, 0)) };
        foreach (var f in functions)
        {
            var label = Tr.T("drill-text-3", ("str", Str(f, "short")), ("where", Where(f)));
            var open = Tr.T("drill-enter", ("str", Str(f, "short")));
            if (handoff != null)
            {
                var detail = FunctionRelations.Detail(f);
                label += " · " + detail;
                open += $" · {Tr.T(handoff)} · {detail}";
                if (Changed(f) is { Length: > 0 } changed) open += Tr.T("drill-text-2", ("changed", changed));
            }
            var row = Kit.Ghost(null, label, () => { flyout.Hide(); shell.DrillInto(Target(f)); }, open);
            if (handoff != null) ToolTipService.SetToolTip(row, label);
            row.HorizontalAlignment = HorizontalAlignment.Stretch;
            row.HorizontalContentAlignment = HorizontalAlignment.Left;
            list.Children.Add(row);
        }
        b.Flyout = flyout;
        return b;
    }

    void Place(FrameworkElement e, double x, double y)
    {
        e.FlowDirection = Tr.Direction;
        Canvas.SetLeft(e, x);
        Canvas.SetTop(e, y);
        cards.Children.Add(e);
        var w = e is Button { Width: > 0 } b ? b.Width : CardW;
        width = Math.Max(width, x + w + Pad);
        height = Math.Max(height, y + (e is Button { Height: > 0 } card ? card.Height : CardH) + Pad);
    }

    TextBlock Heading(string text)
    {
        var t = Kit.Strong(text, wrap: false);
        AutomationProperties.SetHeadingLevel(t, Microsoft.UI.Xaml.Automation.Peers.AutomationHeadingLevel.Level3);
        return t;
    }

    void Line(Point from, Point to, bool handoff = false, bool guess = false)
    {
        var dx = Math.Max(24, Math.Abs(to.X - from.X) / 2);
        var figure = new PathFigure { StartPoint = from };
        figure.Segments.Add(new BezierSegment { Point1 = new Point(from.X + dx, from.Y), Point2 = new Point(to.X - dx, to.Y), Point3 = to });
        var geometry = new PathGeometry();
        geometry.Figures.Add(figure);
        var path = new Microsoft.UI.Xaml.Shapes.Path
        {
            Data = geometry, StrokeThickness = 1.2, Stroke = Res.Brush("ControlStrongStrokeColorDefaultBrush", ActualTheme),
        };
        if (handoff) path.StrokeDashArray = new DoubleCollection { guess ? 1 : 4, 3 };
        lines.Children.Add(path);
    }

    static Point Right(FrameworkElement e) => new(Canvas.GetLeft(e) + CardW, Canvas.GetTop(e) + e.Height / 2);
    static Point Left(FrameworkElement e) => new(Canvas.GetLeft(e), Canvas.GetTop(e) + e.Height / 2);

    // ------------------------------------------------------------------ layers

    void Render(JsonElement layer)
    {
        var here = Str(layer, "kind") + "|" + string.Join("/", Path);
        var same = here == place;
        place = here;
        (double X, double Y) at = (scroll.HorizontalOffset, scroll.VerticalOffset);
        var keep = FocusManager.GetFocusedElement(XamlRoot) is DependencyObject f && IsChild(f)
            ? cards.Children.OfType<Button>().FirstOrDefault(b => IsChild(f, b))?.Tag as string : null;
        cards.Children.Clear();
        lines.Children.Clear();
        working.Clear();
        uncommitted = 0;
        width = height = 0;
        switch (Str(layer, "kind"))
        {
            case "step": RenderStep(layer); break;
            case "stage": RenderStage(layer); break;
            case "file": RenderFile(layer); break;
            case "module": RenderModule(layer); break;
            case "function": RenderFunction(layer); break;
        }
        surface.Width = cards.Width = lines.Width = halo.Width = Math.Max(width, 200);
        surface.Height = cards.Height = lines.Height = halo.Height = Math.Max(height, 200);
        var accent = Palette.For(ActualTheme).Accent;
        halo.Show(working.Select(w => (w.Id, new Rect(Canvas.GetLeft(w.Card), Canvas.GetTop(w.Card), CardW, w.Card.Height))), accent);
        // The legend names the marks on screen and nothing else.
        var paths = lines.Children.OfType<Microsoft.UI.Xaml.Shapes.Path>();
        var marks = new List<string>();
        if (paths.Any(p => p.StrokeDashArray?.Count > 0))
        {
            if (paths.Any(p => !(p.StrokeDashArray?.Count > 0))) marks.Add(Tr.T("drill-direct-lines"));
            if (paths.Any(p => p.StrokeDashArray is { Count: > 0 } dash && dash[0] == 4)) marks.Add(Tr.T("drill-handoff-lines"));
            if (paths.Any(p => p.StrokeDashArray is { Count: > 0 } dash && dash[0] == 1)) marks.Add(Tr.T("drill-type-lines"));
            marks.Add(Tr.T("drill-unreviewed-links"));
        }
        else marks.Add(Tr.T("drill-lines-are-calls-worked-2"));
        if (working.Count > 0) marks.Add(Tr.T("drill-glow-agent-changing"));
        if (uncommitted > 0) marks.Add(Tr.T("drill-green-frame-uncommitted-changes"));
        legend.Text = string.Join(Tr.T("group-drawn-end"), marks) + Tr.T("group-drawn-end");
        if (same)
        {
            // Only the marks changed: the view stays where it was, and so does the keyboard.
            scroll.ChangeView(at.X, at.Y, null, disableAnimation: true);
            if (keep != null)
                DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
                    cards.Children.OfType<Button>().FirstOrDefault(b => b.Tag as string == keep)?.Focus(FocusState.Programmatic)));
            return;
        }
        scroll.ChangeView(0, 0, 1f, disableAnimation: true);
        // The first card takes the keyboard, so the arrow keys work at once.
        DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
        {
            if (FocusManager.GetFocusedElement(XamlRoot) is not DependencyObject focused || !IsChild(focused))
                cards.Children.OfType<Button>().FirstOrDefault(b => b.IsTabStop)?.Focus(FocusState.Programmatic);
        }));
    }

    bool IsChild(DependencyObject e) => IsChild(e, cards);

    static bool IsChild(DependencyObject e, DependencyObject parent)
    {
        for (var p = e; p != null; p = VisualTreeHelper.GetParent(p)) if (p == parent) return true;
        return false;
    }

    static string Count(JsonElement layer)
    {
        var n = List(layer, "functions").Count();
        return n == 0 ? Tr.T("drill-no-functions-found") : Tr.T("drill-worked-out-from-code", ("n", n));
    }

    /// <summary>
    /// Functions placed left to right by how deep in the calls among them they are: what nothing here calls stands first.
    /// Calls that go back to an earlier column are still drawn.
    /// </summary>
    List<Button> RenderGraph(JsonElement layer, List<JsonElement> functions, double top = Pad, double left = Pad)
    {
        var n = functions.Count;
        var calls = List(layer, "calls").Select(c => (c[0].GetInt32(), c[1].GetInt32())).Where(c => c.Item1 < n && c.Item2 < n).ToList();
        var depth = new int[n];
        var next = Enumerable.Range(0, n).Select(i => calls.Where(c => c.Item1 == i).Select(c => c.Item2).ToList()).ToArray();
        var hasCaller = new bool[n];
        foreach (var (_, to) in calls) hasCaller[to] = true;
        // Longest path from a function nothing calls, along calls that do not close a loop.
        var state = new int[n];
        void Visit(int i, int d)
        {
            if (state[i] == 1 || d <= depth[i] && state[i] == 2) return;
            depth[i] = Math.Max(depth[i], d);
            state[i] = 1;
            foreach (var j in next[i]) Visit(j, d + 1);
            state[i] = 2;
        }
        for (var i = 0; i < n; i++) if (!hasCaller[i]) Visit(i, 0);
        for (var i = 0; i < n; i++) if (state[i] == 0) Visit(i, 0);
        var rows = new int[n == 0 ? 0 : depth.Max() + 1];
        var placed = new List<Button>();
        for (var i = 0; i < n; i++)
        {
            var card = Function(functions[i]);
            Place(card, left + depth[i] * (CardW + GapX), top + rows[depth[i]]++ * (CardH + GapY));
            placed.Add(card);
        }
        foreach (var (a, b) in calls) Line(Right(placed[a]), Left(placed[b]));
        return placed;
    }

    void RenderStep(JsonElement layer)
    {
        var functions = List(layer, "functions").ToList();
        var d = shell.Data;
        var id = Str(layer, "id");
        var (prev, next) = d?.Around(new[] { id }) ?? (null, null);
        // Where the step's work comes from and goes to on the map, as ways out of this layer.
        var left = Pad;
        if (prev != null)
        {
            var from = Card(Tr.T("drill-from", ("id", prev.Id)), prev.Title, Tr.T("drill-previous-step-enter", ("id", prev.Id), ("title", prev.Title)), null, () => shell.DrillSibling(prev.Id));
            Place(from, Pad, Pad);
            left += CardW + GapX;
        }
        var placed = RenderGraph(layer, functions, Pad, left);
        double y = Pad + (placed.Count == 0 ? 0 : placed.Max(c => Canvas.GetTop(c)) + CardH + GapY * 2 - Pad);
        if (prev != null && placed.Count > 0) Line(Right((FrameworkElement)cards.Children[0]), Left(placed[0]));
        if (next != null)
        {
            // After the functions; with none, after the files and other locations, which stand in the first column.
            var x = (placed.Count == 0 ? left : placed.Max(c => Canvas.GetLeft(c))) + CardW + GapX;
            var to = Card(Tr.T("drill-text-4", ("id", next.Id)), next.Title, Tr.T("drill-next-step-enter", ("id", next.Id), ("title", next.Title)), null, () => shell.DrillSibling(next.Id));
            Place(to, x, Pad);
            if (placed.Count > 0) Line(Right(placed[^1]), Left(to));
        }
        // Code locations that name a file, or a name the code does not have (any more), or has more than once.
        foreach (var file in List(layer, "files"))
        {
            var path = Str(file, "file");
            var fileName = path.Contains('/') ? path[(path.LastIndexOf('/') + 1)..] : path;
            var card = Card(fileName, Tr.T("drill-whole-file", ("int", Int(file, "functions"))), Tr.T("drill-file-enter", ("fileName", fileName), ("int", Int(file, "functions"))), path,
                () => shell.DrillInto(new JsonObject { ["kind"] = "file", ["file"] = path }));
            Place(card, left, y);
            y += CardH + GapY;
        }
        foreach (var entry in List(layer, "entries"))
        {
            var found = Str(entry, "found");
            if (found == "one") continue;
            var title = Str(entry, "name");
            if (found == "none")
            {
                var gone = Card(title, Tr.T("drill-function-can-t-be"), Tr.T("drill-function-can-t-be-2", ("title", title)), Str(entry, "file"), null);
                gone.Opacity = 0.7;
                Place(gone, left, y);
            }
            else
            {
                var many = List(entry, "candidates").ToList();
                var b = Folded(Tr.T("drill-with-name", ("title", title), ("count", many.Count)), Tr.T("drill-functions-are-named-pick", ("title", title), ("count", many.Count)), many);
                Place(b, left, y);
            }
            y += CardH + GapY;
        }
        var files = List(layer, "files").Count();
        var parts = new List<string>();
        if (functions.Count > 0) parts.Add(Tr.T("drill-text-5", ("count", functions.Count)));
        if (files > 0) parts.Add(Tr.T("drill-text-6", ("files", files)));
        Summary = parts.Count == 0 ? Tr.T("drill-step-has-no-code") : string.Join(Tr.T("kit-duty-sep"), parts) + Tr.T("drill-worked-out-from-code-2");
    }

    void RenderStage(JsonElement layer)
    {
        RenderGraph(layer, List(layer, "functions").ToList());
        var more = Int(layer, "more");
        Summary = Count(layer) + (more > 0 ? Tr.T("drill-more-not-drawn", ("more", more)) : "");
        if (more > 0) Place(Kit.Hint(Tr.T("drill-stage-has-not-drawn", ("more", more)), ui: true), Pad, height);
    }

    void RenderFile(JsonElement layer)
    {
        RenderGraph(layer, List(layer, "functions").ToList());
        var more = Int(layer, "more");
        Summary = Count(layer) + (more > 0 ? Tr.T("drill-more-not-drawn", ("more", more)) : "");
        if (more > 0) Place(Kit.Hint(Tr.T("drill-file-has-not-drawn", ("more", more)), ui: true), Pad, height);
    }

    void RenderModule(JsonElement layer)
    {
        var y = Pad;
        var total = 0;
        foreach (var use in List(layer, "uses"))
        {
            var head = Heading($"{Str(use, "title")} · {Str(use, "how")}");
            Place(head, Pad, y);
            y += GroupH;
            var x = Pad;
            var functions = List(use, "functions").ToList();
            if (functions.Count == 0)
            {
                Place(Kit.Hint(Tr.T("drill-step-has-no-code-2"), ui: true), Pad, y);
                y += GroupH;
                continue;
            }
            foreach (var f in functions)
            {
                if (x + CardW > Pad + 4 * (CardW + GapY)) { x = Pad; y += CardH + GapY; }
                Place(Function(f), x, y);
                x += CardW + GapY;
                total++;
            }
            y += CardH + GapY * 2;
        }
        Summary = total == 0 ? Tr.T("drill-no-step-uses-yet") : Tr.T("drill-used-by-worked-out", ("list", List(layer, "uses").Count()), ("total", total));
    }

    void RenderFunction(JsonElement layer)
    {
        var center = layer.GetProperty("function");
        var x0 = Pad;
        var x1 = Pad + CardW + GapX;
        var x2 = x1 + CardW + GapX;
        var callers = layer.TryGetProperty("callers", out var c) ? c : default;
        var callees = layer.TryGetProperty("callees", out var e) ? e : default;
        // A row of column headings, then the callers under the step they belong to, the function, and what it calls.
        var top = Pad + GroupH + GapY;
        var y = top;
        var left = new List<Button>();
        foreach (var group in List(callers, "groups"))
        {
            Place(Heading(Str(group, "title")), x0, y);
            y += GroupH;
            foreach (var f in List(group, "functions"))
            {
                var card = Function(f);
                Place(card, x0, y);
                left.Add(card);
                y += CardH + GapY;
            }
        }
        y = Extras(callers, x0, y, Tr.T("drill-calls"));
        var incoming = new List<(Button Card, bool Guess)>();
        var outgoing = new List<(Button Card, bool Guess)>();
        int HandOffCount(string side) => List(layer, side).Count() + List(layer, side + "Tests").Count() + Int(layer, side + "More");
        int from = HandOffCount("handedFrom"), to = HandOffCount("handsTo");
        var leftBottom = RenderHandOffs("handedFrom", "drill-handed-from", x0, y, incoming);
        y = top + GroupH;
        var right = new List<Button>();
        foreach (var group in List(callees, "groups"))
            foreach (var f in List(group, "functions"))
            {
                var card = Function(f);
                Place(card, x2, y);
                right.Add(card);
                y += CardH + GapY;
            }
        var common = List(callees, "common").ToList();
        if (common.Count > 0)
        {
            var names = string.Join(Tr.T("list-sep"), common.Take(2).Select(f => Str(f, "short")));
            Place(Folded(Tr.T("drill-common", ("names", names), ("common", (common.Count > 2 ? Tr.T("drill-more", ("count", common.Count)) : ""))),
                Tr.T("drill-called-from-many-places", ("count", common.Count)), common), x2, y);
            y += CardH + GapY;
        }
        y = Extras(callees, x2, y, Tr.T("drill-calls-2"));
        if (Int(callees, "outside") is var outside and > 0)
        {
            Place(Kit.Hint(Tr.T("drill-library-functions-or-code", ("outside", outside)), ui: true), x2, y);
            y += GroupH;
        }
        y = RenderHandOffs("handsTo", "drill-hands-to", x2, y == top + GroupH ? top : y, outgoing);
        double RenderHandOffs(string side, string heading, double x, double at, List<(Button Card, bool Guess)> drawn)
        {
            if (HandOffCount(side) == 0) return at;
            Place(Kit.Hint(Tr.T(heading), ui: true), x, at);
            at += GroupH;
            foreach (var f in List(layer, side))
            {
                var card = Function(f, handoff: heading);
                Place(card, x, at);
                drawn.Add((card, FunctionRelations.IsGuess(f)));
                at += card.Height + GapY;
            }
            var tests = List(layer, side + "Tests").ToList();
            if (tests.Count > 0)
            {
                Place(Folded(Tr.T("drill-tests", ("count", tests.Count)), Tr.T("drill-folded-open-pick-one", ("verb", Tr.T(heading)), ("count", tests.Count)), tests, heading), x, at);
                at += CardH / 1.5 + GapY;
            }
            int more = Int(layer, side + "More");
            if (more > 0)
            {
                Place(Kit.Hint(Tr.T("drill-more-not-drawn-2", ("more", more)), ui: true), x, at);
                at += GroupH;
            }
            return at;
        }
        // The function in the middle, level with the first function on either side.
        var me = Function(center, center: true);
        var cy = top + GroupH;
        Place(me, x1, cy);
        Place(Heading(left.Count > 0 || List(callers, "tests").Any() || List(callers, "maybe").Any() ? Tr.T("drill-who-calls") : Tr.T(from > 0 ? "drill-no-direct-caller" : "drill-nobody-found-calling")), x0, Pad);
        Place(Heading(right.Count > 0 || common.Count > 0 || List(callees, "maybe").Any() || List(callees, "tests").Any()
            ? Tr.T("drill-what-calls") : Tr.T(to > 0 ? "drill-no-direct-callee" : "drill-calls-no-function-in")), x2, Pad);
        foreach (var (card, guess) in incoming) Line(Right(card), Left(me), handoff: true, guess: guess);
        foreach (var (card, guess) in outgoing) Line(Right(me), Left(card), handoff: true, guess: guess);
        foreach (var card in left) Line(Right(card), Left(me));
        foreach (var card in right) Line(Right(me), Left(card));
        // The interfaces its code uses, as ways into them.
        var below = cy + CardH + GapY;
        foreach (var m in List(center, "modules"))
        {
            var id = m.GetString() ?? "";
            if (shell.Data?.ModById.GetValueOrDefault(id) is not { } module) continue;
            var link = Kit.Ghost("\uE950", Tr.T("drill-uses", ("name", module.Name)), () => shell.Enter(id, further: true), Tr.T("drill-enter-interface-see-functions", ("name", module.Name)));
            Place(link, x1, below);
            below += 36;
        }
        var unlinked = layer.TryGetProperty("unlinked", out var u) && u.ValueKind == JsonValueKind.True;
        if (unlinked) Place(Kit.Hint(Tr.T("drill-function-has-no-recorded"), ui: true), x1, below);
        var callerCount = left.Count + Int(callers, "more") + List(callers, "tests").Count();
        var calleeCount = right.Count + common.Count + Int(callees, "more");
        Summary = unlinked ? Tr.T("drill-code-only-no-calls") : Tr.T("drill-called-from-calls-worked", ("callerCount", callerCount), ("calleeCount", calleeCount));
        if (from + to > 0) Summary += " · " + Tr.T("drill-handoff-counts", ("from", from), ("to", to));
        height = Math.Max(height, Math.Max(leftBottom, y) + Pad);
    }

    /// <summary>Under a side: tests and ambiguous calls folded into one button each, and how many more there are.</summary>
    double Extras(JsonElement side, double x, double y, string verb)
    {
        var tests = List(side, "tests").ToList();
        if (tests.Count > 0)
        {
            Place(Folded(Tr.T("drill-tests", ("count", tests.Count)), Tr.T("drill-folded-open-pick-one", ("verb", verb), ("count", tests.Count)), tests), x, y);
            y += CardH / 1.5 + GapY;
        }
        foreach (var maybe in List(side, "maybe"))
        {
            var options = maybe.EnumerateArray().ToList();
            var names = string.Join(Tr.T("drill-or"), options.Take(2).Select(f => Str(f, "short")));
            Place(Folded(Tr.T("drill-maybe", ("names", names)), Tr.T("drill-function-may-be-code", ("verb", verb), ("names", names)), options), x, y);
            y += CardH / 1.5 + GapY;
        }
        if (Int(side, "more") is var more and > 0)
        {
            Place(Kit.Hint(Tr.T("drill-more-not-drawn-2", ("more", more)), ui: true), x, y);
            y += GroupH;
        }
        return y;
    }
}
