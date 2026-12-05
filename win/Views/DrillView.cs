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
    readonly TextBlock legend = Kit.Hint("线是从代码推断出来的调用，没有人审过。", wrap: false);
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
        AutomationProperties.SetName(crumbs, "所在位置");
        RegisterPropertyChangedCallback(VisibilityProperty, (_, _) => halo.Pause(Visibility != Visibility.Visible));
        surface.Children.Add(lines);
        surface.Children.Add(cards);
        surface.Children.Add(halo);
        scroll = new ScrollViewer
        {
            Content = surface, HorizontalScrollMode = ScrollMode.Auto, VerticalScrollMode = ScrollMode.Auto,
            HorizontalScrollBarVisibility = ScrollBarVisibility.Auto, VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
            ZoomMode = ZoomMode.Enabled, MinZoomFactor = 0.4f, MaxZoomFactor = 2f,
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
        var items = new List<string> { "全图" };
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
            if (status == "reading") Summary += " · 正在重新读代码";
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
            Summary = "没能读到这一层";
            var retry = Kit.Primary("\uE72C", "再试一次", () => shell.Ask("drillRetry"));
            state.Child = Kit.Empty("\uE783", "没能读到这一层", problem, status == "failed" ? retry : null);
        }
        else
        {
            Summary = "正在读代码…";
            var ring = new ProgressRing { IsActive = true, Width = 32, Height = 32 };
            var panel = Kit.Column(12, ring, Kit.Strong("正在读代码"), Kit.Hint("第一次要几秒钟；之后在各层之间走，都是马上出来。"));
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
        return steps.Count > 0 ? $"{string.Join("、", steps)} · {at}" : at;
    }

    static JsonObject Target(JsonElement f) => new()
    {
        ["kind"] = "function", ["file"] = Str(f, "file"), ["name"] = Str(f, "name"), ["line"] = Int(f, "line"),
    };

    Button Card(string title, string sub, string name, string? tip, Action? open, bool center = false)
    {
        var head = Kit.Strong(title, wrap: false);
        head.TextTrimming = TextTrimming.CharacterEllipsis;
        var below = Kit.Hint(sub, wrap: false);
        below.TextTrimming = TextTrimming.CharacterEllipsis;
        var b = new Button
        {
            Content = Kit.Column(4, head, below), Width = CardW, Height = CardH, Padding = new Thickness(12, 8, 12, 8),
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
        "task" => "Agent 正在改",
        "work" => "有还没提交的改动",
        _ => "",
    };

    Button Function(JsonElement f, bool center = false)
    {
        var shortName = Str(f, "short");
        var where = Where(f);
        var changed = Changed(f);
        var modules = string.Join("、", List(f, "modules").Select(m => shell.Data?.ModById.GetValueOrDefault(m.GetString() ?? "")?.Name).Where(n => n != null));
        var name = $"函数 {shortName}，{where}" + (changed.Length > 0 ? $"，{changed}" : "") + (center ? "" : "。进入看它调用了谁");
        var tip = $"{Str(f, "name")}\n{Str(f, "file")} 第 {Int(f, "line")}–{Int(f, "endLine")} 行" +
            (modules.Length > 0 ? $"\n用到接口：{modules}" : "") + (changed.Length > 0 ? $"\n{changed}" : "");
        var card = Card(shortName, where, name, tip, center ? null : () => shell.DrillInto(Target(f)), center);
        card.Tag = $"{Str(f, "file")}:{Int(f, "line")}";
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
    Button Folded(string text, string name, IReadOnlyList<JsonElement> functions)
    {
        var b = Kit.Ghost("\uE712", text, () => { }, name);
        var list = Kit.Column(4);
        var flyout = new Flyout { Content = Kit.Scroll(list, new Thickness(0, 0, 12, 0)) };
        foreach (var f in functions)
        {
            var row = Kit.Ghost(null, $"{Str(f, "short")}　{Where(f)}", () => { flyout.Hide(); shell.DrillInto(Target(f)); }, $"进入 {Str(f, "short")}");
            row.HorizontalAlignment = HorizontalAlignment.Stretch;
            row.HorizontalContentAlignment = HorizontalAlignment.Left;
            list.Children.Add(row);
        }
        b.Flyout = flyout;
        return b;
    }

    void Place(FrameworkElement e, double x, double y)
    {
        Canvas.SetLeft(e, x);
        Canvas.SetTop(e, y);
        cards.Children.Add(e);
        var w = e is Button { Width: > 0 } b ? b.Width : CardW;
        width = Math.Max(width, x + w + Pad);
        height = Math.Max(height, y + CardH + Pad);
    }

    TextBlock Heading(string text)
    {
        var t = Kit.Strong(text, wrap: false);
        AutomationProperties.SetHeadingLevel(t, Microsoft.UI.Xaml.Automation.Peers.AutomationHeadingLevel.Level3);
        return t;
    }

    void Line(Point from, Point to)
    {
        var dx = Math.Max(24, Math.Abs(to.X - from.X) / 2);
        var figure = new PathFigure { StartPoint = from };
        figure.Segments.Add(new BezierSegment { Point1 = new Point(from.X + dx, from.Y), Point2 = new Point(to.X - dx, to.Y), Point3 = to });
        var geometry = new PathGeometry();
        geometry.Figures.Add(figure);
        lines.Children.Add(new Microsoft.UI.Xaml.Shapes.Path
        {
            Data = geometry, StrokeThickness = 1.2, Stroke = Res.Brush("ControlStrongStrokeColorDefaultBrush", ActualTheme),
        });
    }

    static Point Right(FrameworkElement e) => new(Canvas.GetLeft(e) + CardW, Canvas.GetTop(e) + CardH / 2);
    static Point Left(FrameworkElement e) => new(Canvas.GetLeft(e), Canvas.GetTop(e) + CardH / 2);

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
        halo.Show(working.Select(w => (w.Id, new Rect(Canvas.GetLeft(w.Card), Canvas.GetTop(w.Card), CardW, CardH))), accent);
        // The legend names the marks on screen and nothing else.
        var marks = new List<string> { "线是从代码推断出来的调用，没有人审过" };
        if (working.Count > 0) marks.Add("光环：Agent 正在改");
        if (uncommitted > 0) marks.Add("绿框：有还没提交的改动");
        legend.Text = string.Join("。", marks) + "。";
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
        return n == 0 ? "没有找到函数" : $"{n} 个函数 · 由代码推断";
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
        var (prev, next) = d?.Around([id]) ?? (null, null);
        // Where the step's work comes from and goes to on the map, as ways out of this layer.
        var left = Pad;
        if (prev != null)
        {
            var from = Card($"从 {prev.Id}", prev.Title, $"上一步 {prev.Id} {prev.Title}，进入它", null, () => shell.DrillSibling(prev.Id));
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
            var to = Card($"交给 {next.Id}", next.Title, $"下一步 {next.Id} {next.Title}，进入它", null, () => shell.DrillSibling(next.Id));
            Place(to, x, Pad);
            if (placed.Count > 0) Line(Right(placed[^1]), Left(to));
        }
        // Code locations that name a file, or a name the code does not have (any more), or has more than once.
        foreach (var file in List(layer, "files"))
        {
            var path = Str(file, "file");
            var fileName = path.Contains('/') ? path[(path.LastIndexOf('/') + 1)..] : path;
            var card = Card(fileName, $"整个文件 · {Int(file, "functions")} 个函数", $"文件 {fileName}，{Int(file, "functions")} 个函数，进入它", path,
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
                var gone = Card(title, "代码里找不到这个函数", $"{title}：代码里找不到这个函数，地图上的这个位置要更新", Str(entry, "file"), null);
                gone.Opacity = 0.7;
                Place(gone, left, y);
            }
            else
            {
                var many = List(entry, "candidates").ToList();
                var b = Folded($"{title}：同名的有 {many.Count} 个", $"{title} 同名的有 {many.Count} 个，选一个进入", many);
                Place(b, left, y);
            }
            y += CardH + GapY;
        }
        var files = List(layer, "files").Count();
        var parts = new List<string>();
        if (functions.Count > 0) parts.Add($"{functions.Count} 个函数");
        if (files > 0) parts.Add($"{files} 个文件");
        Summary = parts.Count == 0 ? "这一步没有写代码位置" : string.Join("，", parts) + " · 由代码推断";
    }

    void RenderStage(JsonElement layer)
    {
        RenderGraph(layer, List(layer, "functions").ToList());
        var more = Int(layer, "more");
        Summary = Count(layer) + (more > 0 ? $"，另有 {more} 个没画出来" : "");
        if (more > 0) Place(Kit.Hint($"这一段还有 {more} 个函数没画出来；进入其中一步能看到它的全部函数。"), Pad, height);
    }

    void RenderFile(JsonElement layer)
    {
        RenderGraph(layer, List(layer, "functions").ToList());
        var more = Int(layer, "more");
        Summary = Count(layer) + (more > 0 ? $"，另有 {more} 个没画出来" : "");
        if (more > 0) Place(Kit.Hint($"这个文件还有 {more} 个函数没画出来；从调用它们的函数进去能找到。"), Pad, height);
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
                Place(Kit.Hint("这一步没有写到函数的代码位置。"), Pad, y);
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
        Summary = total == 0 ? "还没有步骤用到它" : $"{List(layer, "uses").Count()} 步用到它 · {total} 个函数 · 由代码推断";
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
        y = Extras(callers, x0, y, "调用它");
        var leftBottom = y;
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
            var names = string.Join("、", common.Take(2).Select(f => Str(f, "short")));
            Place(Folded($"常用：{names}{(common.Count > 2 ? $" 等 {common.Count} 个" : "")}",
                $"它调用的常用函数 {common.Count} 个：被很多地方调用，收起来了。打开选一个进入", common), x2, y);
            y += CardH + GapY;
        }
        y = Extras(callees, x2, y, "它调用");
        if (Int(callees, "outside") is var outside and > 0)
        {
            Place(Kit.Hint($"另有 {outside} 处调用库函数或这个项目之外的代码，没有画出来。"), x2, y);
            y += GroupH;
        }
        // The function in the middle, level with the first function on either side.
        var me = Function(center, center: true);
        var cy = top + GroupH;
        Place(me, x1, cy);
        Place(Heading(left.Count > 0 || List(callers, "tests").Any() || List(callers, "maybe").Any() ? "谁调用它" : "没有找到谁调用它"), x0, Pad);
        Place(Heading(right.Count > 0 || common.Count > 0 || List(callees, "maybe").Any() || List(callees, "tests").Any()
            ? "它调用谁" : "它没有调用这个项目里的函数"), x2, Pad);
        foreach (var card in left) Line(Right(card), Left(me));
        foreach (var card in right) Line(Right(me), Left(card));
        // The interfaces its code uses, as ways into them.
        var below = cy + CardH + GapY;
        foreach (var m in List(center, "modules"))
        {
            var id = m.GetString() ?? "";
            if (shell.Data?.ModById.GetValueOrDefault(id) is not { } module) continue;
            var link = Kit.Ghost("\uE950", $"用到 {module.Name}", () => shell.Enter(id, further: true), $"进入接口 {module.Name}，看用到它的函数");
            Place(link, x1, below);
            below += 36;
        }
        var unlinked = layer.TryGetProperty("unlinked", out var u) && u.ValueKind == JsonValueKind.True;
        if (unlinked) Place(Kit.Hint("这个函数没有调用关系的记录，只能看它的代码。"), x1, below);
        var callerCount = left.Count + Int(callers, "more") + List(callers, "tests").Count();
        var calleeCount = right.Count + common.Count + Int(callees, "more");
        Summary = unlinked ? "只有代码，没有调用关系" : $"被 {callerCount} 处调用 · 调用 {calleeCount} 个 · 由代码推断";
        height = Math.Max(height, Math.Max(leftBottom, y) + Pad);
    }

    /// <summary>Under a side: tests and ambiguous calls folded into one button each, and how many more there are.</summary>
    double Extras(JsonElement side, double x, double y, string verb)
    {
        var tests = List(side, "tests").ToList();
        if (tests.Count > 0)
        {
            Place(Folded($"测试 · {tests.Count} 处", $"{verb}的测试 {tests.Count} 处，收起来了。打开选一个进入", tests), x, y);
            y += CardH / 1.5 + GapY;
        }
        foreach (var maybe in List(side, "maybe"))
        {
            var options = maybe.EnumerateArray().ToList();
            var names = string.Join(" 或 ", options.Take(2).Select(f => Str(f, "short")));
            Place(Folded($"可能是 {names}", $"{verb}的函数可能是 {names}，代码里有同名的几个，选一个进入", options), x, y);
            y += CardH / 1.5 + GapY;
        }
        if (Int(side, "more") is var more and > 0)
        {
            Place(Kit.Hint($"还有 {more} 个没画出来。"), x, y);
            y += GroupH;
        }
        return y;
    }
}
