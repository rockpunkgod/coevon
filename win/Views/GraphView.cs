using System.Numerics;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.Graphics.Canvas;
using Microsoft.Graphics.Canvas.Brushes;
using Microsoft.Graphics.Canvas.Geometry;
using Microsoft.Graphics.Canvas.Text;
using Microsoft.Graphics.Canvas.UI.Xaml;
using Microsoft.UI.Input;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;
using Windows.System;
using Windows.UI;

namespace ArchMap.Views;

/// <summary>The 全图 view: the whole map drawn with Win2D, with its own camera, semantic zoom and focus highlighting.</summary>
public sealed partial class GraphView : UserControl
{
    readonly CanvasControl canvas;
    readonly Halo halo;
    readonly IShell host;
    HashSet<string> running = [];
    // steps with changes not yet committed in the checkout, by anyone (light mode)
    HashSet<string> changed = [];
    MapData? data;
    GraphLayout? L;
    Palette pal = Palette.For(ElementTheme.Dark);

    // camera: world point shown at the top-left corner, and the scale
    double camX, camY, zoom = 1;
    double fromX, fromY, fromZ, toX, toY, toZ, animStart = -1, animDur;
    // autoFit: the whole map is still shown, so a new window size fits it again. Moving the map ends that.
    bool fitted, autoFit;
    // The item last brought into view. A new window size keeps it in view until the map is moved or something else is selected.
    // Fresh: the map was opened at it, so its place is worked out from the whole map for every size. It then makes no difference
    // whether the map or the window's size is ready first.
    (string Id, bool ZoomIn, bool Fresh)? lastShown;
    public event Action<double>? ZoomChanged;

    // pointer
    string? hoverId;
    Route? hoverRoute;
    bool hoverMark;
    string? hoverMarkTip;
    Point downAt;
    bool pressed, panning;
    double panX0, panY0;
    readonly ToolTip tip = new() { Placement = Microsoft.UI.Xaml.Controls.Primitives.PlacementMode.Mouse };
    readonly DispatcherTimer tipTimer = new() { Interval = TimeSpan.FromMilliseconds(650) };
    string? tipFor;

    // focus highlighting, eased per item
    readonly Dictionary<string, float> glow = new();
    float dimT, dimTarget;
    DateTime last = DateTime.Now;
    bool rendering;

    // the agents' work from the map's overlay (RunOverlay), read again whenever it or the board's filter changes
    Dictionary<string, StepRun> runs = new();
    List<(ActivityEvent Proposal, TaskActivity? Task, List<ProposalItem> Items)> proposals = new();
    // marks drawn this frame that open something when clicked (questions, proposals), in screen coordinates
    readonly List<(Rect R, Action<Point> Open, string? Tip, int Priority)> marks = new();
    // who works on a focused step and how far it got, drawn under its row once the cards are drawn
    readonly List<(Rect Row, string Text)> callouts = new();

    public bool AllEdges { get; set; }

    public GraphView(IShell host)
    {
        this.host = host;
        canvas = new CanvasControl { ClearColor = Microsoft.UI.Colors.Transparent };
        canvas.Draw += OnCanvasDraw;
        canvas.CreateResources += (_, _) => { formats.Clear(); iconFormats.Clear(); dots = null; arrowhead = null; };
        RunOverlay.Changed += OnOverlay;
        halo = new Halo();
        Content = new Grid { Children = { canvas, halo } };
        // The map reads left to right in every language, Arabic too: what runs first is on the left.
        FlowDirection = FlowDirection.LeftToRight;
        IsTabStop = true;
        UseSystemFocusVisuals = false;
        TabFocusNavigation = KeyboardNavigationMode.Once;
        ToolTipService.SetToolTip(canvas, tip);
        tip.IsEnabled = true;
        tipTimer.Tick += (_, _) => { tipTimer.Stop(); ShowTip(); };
        canvas.PointerMoved += OnPointerMoved;
        canvas.PointerPressed += OnPointerPressed;
        canvas.PointerReleased += OnPointerReleased;
        canvas.PointerExited += (_, _) => { hoverMark = false; hoverMarkTip = null; SetHover(null, null); tipTimer.Stop(); tip.IsOpen = false; };
        canvas.PointerWheelChanged += OnWheel;
        canvas.PointerCaptureLost += (_, _) =>
        {
            pressed = panning = hoverMark = selecting = false;
            hoverMarkTip = null; ProtectedCursor = null;
            canvas.Invalidate();
        };
        canvas.DoubleTapped += OnDoubleTapped;
        canvas.RightTapped += OnRightTapped;
        canvas.ManipulationMode = ManipulationModes.Scale | ManipulationModes.TranslateX | ManipulationModes.TranslateY | ManipulationModes.TranslateInertia;
        canvas.ManipulationDelta += OnManipulation;
        SizeChanged += (_, e) => OnSized(e.NewSize.Width);
        GotFocus += (_, _) => canvas.Invalidate();
        LostFocus += (_, _) => canvas.Invalidate();
        ActualThemeChanged += (_, _) => { pal.Refresh(ActualTheme); canvas.Invalidate(); };
        Loaded += (_, _) => { pal.Refresh(ActualTheme); canvas.Invalidate(); };
        Unloaded += (_, _) => StopRendering();
        RegisterPropertyChangedCallback(VisibilityProperty, (_, _) => halo.Pause(Visibility != Visibility.Visible));
    }

    public double Zoom => zoom;

    /// <summary>Text on the map never goes below these sizes (Windows' caption is 12); what does not fit is left out.</summary>
    const float MinStepText = 12, MinIdText = 11;

    /// <summary>A band's title: 14 at full size, never under the step names' floor.</summary>
    float BandTitleSize => Math.Clamp(14 * (float)zoom, 12, 16);

    // ------------------------------------------------------------------ data and state

    public void SetData(MapData d, bool keepView)
    {
        if (data != null) data.Overlay.Changed -= OnOverlayChanged;
        data = d;
        d.Overlay.Changed += OnOverlayChanged;
        L = GraphLayout.Build(d);
        glow.Clear();
        // Another map's marks never fade out over this one.
        outlineFades.Clear();
        requirementFades.Clear();
        ReadOverlay();
        if (!keepView) lastShown = null;
        if (!keepView || !fitted) { fitted = false; if (ActualWidth > 0) Place(); }
        canvas.Invalidate();
    }

    void OnOverlayChanged(object? sender, EventArgs e) => OnOverlay();

    void OnOverlay()
    {
        ReadOverlay();
        var nextDim = host.Highlight != null || RunOverlay.Preview != null ? 1f : 0f;
        if (nextDim != dimTarget)
        {
            dimTarget = nextDim;
            StartRendering();
        }
        else canvas.Invalidate();
    }

    void ReadOverlay()
    {
        if (data == null) return;
        runs = RunOverlay.Steps(data);
        proposals = RunOverlay.Proposals(data, all: false).Select(x => (x.Proposal, x.Task, RunOverlay.ProposalItems(x.Proposal))).ToList();
        SyncFades();
    }

    /// <summary>Steps with changes not yet committed, whoever made them.</summary>
    public void SetChanged(IEnumerable<string> steps)
    {
        var next = steps.ToHashSet();
        if (next.SetEquals(changed)) return;
        changed = next;
        canvas.Invalidate();
    }

    /// <summary>Steps an agent is working on right now.</summary>
    public void SetRunning(IEnumerable<string> steps)
    {
        running = [.. steps];
        canvas.Invalidate();
    }

    /// <summary>The motion setting changed, so the rings are made again with or without their breathing.</summary>
    public void RestartHalo()
    {
        halo.Show([], pal.Accent);
        canvas.Invalidate();
    }

    /// <summary>Selection, trace or search changed.</summary>
    public void Refresh()
    {
        SyncFades();
        dimTarget = host.Highlight != null || RunOverlay.Preview != null ? 1 : 0;
        StartRendering();
    }

    public void Relayout()
    {
        if (data == null) return;
        L = GraphLayout.Build(data);
        canvas.Invalidate();
    }

    // ------------------------------------------------------------------ camera

    Rect Viewport => new(0, 0, Math.Max(1, ActualWidth), Math.Max(1, ActualHeight));

    /// <summary>
    /// Fits the whole map to the window. Its text keeps its floor sizes at every zoom (a step row still holds a whole line at
    /// 44%), so fitting needs no larger zoom than before; text that would not fit folds away instead of shrinking.
    /// </summary>
    public void Fit(bool instant = false)
    {
        if (L == null || ActualWidth < 10) return;
        var b = L.Bounds;
        var z = Math.Min(ActualWidth / b.Width, ActualHeight / b.Height);
        z = Math.Clamp(z, 0.55, 1.0);
        var x = b.Width * z <= ActualWidth ? b.X + b.Width / 2 - ActualWidth / 2 / z : b.X;
        var y = b.Height * z <= ActualHeight ? b.Y + b.Height / 2 - ActualHeight / 2 / z : b.Y;
        AnimateTo(x, y, z, instant ? 0 : Motion.Page);
        fitted = autoFit = true;
    }

    public void ZoomTo(double z, Point? screenAt = null, double dur = Motion.Normal)
    {
        z = Math.Clamp(z, 0.15, 2.5);
        var at = screenAt ?? new Point(ActualWidth / 2, ActualHeight / 2);
        var (tx, ty, tz) = animStart >= 0 ? (toX, toY, toZ) : (camX, camY, zoom);
        var wx = tx + at.X / tz;
        var wy = ty + at.Y / tz;
        AnimateTo(wx - at.X / z, wy - at.Y / z, z, dur);
    }

    public void ZoomBy(double k) => ZoomTo((animStart >= 0 ? toZ : zoom) * k);

    /// <summary>Open the map at an item: the whole map, moved only as far as needed to show the item.</summary>
    public void OpenAt(string id)
    {
        lastShown = (id, false, true);
        Place();
    }

    void Place()
    {
        var item = lastShown;
        Fit(instant: true);
        if (item is not { } at || ActualWidth < 10) return;
        Reveal(at.Id, at.ZoomIn, instant: true);
        lastShown = item;
    }

    void OnSized(double width)
    {
        if (fitted && lastShown is { } last && !host.SelSet.Contains(last.Id)) lastShown = null;
        if (data == null || width <= 0) { canvas.Invalidate(); return; }
        if (!fitted || autoFit || lastShown is { Fresh: true }) Place();
        else if (lastShown is { } item) Reveal(item.Id, item.ZoomIn, instant: true);
        canvas.Invalidate();
    }

    void Moved()
    {
        autoFit = false;
        lastShown = null;
    }

    /// <summary>Bring an item into view (and onto a readable zoom) without jumping when it is already visible.</summary>
    public void Reveal(string id, bool zoomIn = true, bool instant = false)
    {
        if (L == null) return;
        // The map has no size yet. Its first size fits the whole map and then brings this item into view.
        if (!fitted) { lastShown = (id, zoomIn, true); return; }
        Rect? r = L.Rows.TryGetValue(id, out var row) ? row.R : L.Mods.TryGetValue(id, out var m) ? m.R : L.StageById.TryGetValue(id, out var s) ? s.R : null;
        if (r == null) return;
        var z = zoomIn ? Math.Max(zoom, 0.75) : zoom;
        var rr = r.Value;
        var sx = (rr.X - camX) * z;
        var sy = (rr.Y - camY) * z;
        // A request leaves room around the item. Opening the map or resizing it moves it only when the item is cut off.
        var edge = instant ? 8 : 40;
        var visible = z == zoom && sx > edge && sy > edge && sx + rr.Width * z < ActualWidth - edge && sy + rr.Height * z < ActualHeight - edge;
        if (!visible) AnimateTo(rr.X + rr.Width / 2 - ActualWidth / 2 / z, rr.Y + rr.Height / 2 - ActualHeight / 2 / z, z, instant ? 0 : Motion.Page);
        lastShown = (id, zoomIn, false);
    }

    void AnimateTo(double x, double y, double z, double dur)
    {
        Moved();
        if (dur <= 0 || !Motion.Enabled)
        {
            camX = x; camY = y; zoom = z; animStart = -1;
            ZoomChanged?.Invoke(zoom);
            canvas.Invalidate();
            return;
        }
        (fromX, fromY, fromZ) = (camX, camY, zoom);
        (toX, toY, toZ) = (x, y, z);
        animStart = Environment.TickCount64 / 1000.0;
        animDur = dur;
        StartRendering();
    }

    void StartRendering()
    {
        if (!rendering) { rendering = true; last = DateTime.Now; CompositionTarget.Rendering += OnFrame; }
        canvas.Invalidate();
    }

    void StopRendering()
    {
        if (rendering) { rendering = false; CompositionTarget.Rendering -= OnFrame; }
    }

    void OnFrame(object? sender, object e)
    {
        var now = DateTime.Now;
        var dt = (float)Math.Min(0.05, (now - last).TotalSeconds);
        last = now;
        bool busy = false;
        if (animStart >= 0)
        {
            var t = (Environment.TickCount64 / 1000.0 - animStart) / animDur;
            var k = Motion.Decelerate(Math.Min(1, t));
            // zoom eases in log space so it feels even
            zoom = Math.Exp(Math.Log(fromZ) + (Math.Log(toZ) - Math.Log(fromZ)) * k);
            camX = fromX + (toX - fromX) * k;
            camY = fromY + (toY - fromY) * k;
            if (t >= 1) { (camX, camY, zoom) = (toX, toY, toZ); animStart = -1; }
            else busy = true;
            ZoomChanged?.Invoke(zoom);
        }
        float rate = Motion.Enabled ? Math.Min(1, dt / 0.06f) : 1;
        if (Math.Abs(dimT - dimTarget) > 0.004) { dimT += (dimTarget - dimT) * rate; busy = true; } else dimT = dimTarget;
        foreach (var key in glow.Keys.ToList())
        {
            var target = key == hoverId ? 1f : 0f;
            var v = glow[key] + (target - glow[key]) * (Motion.Enabled ? Math.Min(1, dt / 0.05f) : 1);
            if (Math.Abs(v - target) < 0.01) { v = target; if (target == 0) { glow.Remove(key); continue; } }
            else busy = true;
            glow[key] = v;
        }
        busy |= StepFades(dt);
        canvas.Invalidate();
        if (!busy) StopRendering();
    }

    Point ToWorld(Point s) => new(camX + s.X / zoom, camY + s.Y / zoom);
    float SX(double x) => (float)((x - camX) * zoom);
    float SY(double y) => (float)((y - camY) * zoom);
    Rect S(Rect r) => new((r.X - camX) * zoom, (r.Y - camY) * zoom, r.Width * zoom, r.Height * zoom);

    // ------------------------------------------------------------------ hit testing

    (string? Id, Route? Route) HitTest(Point screen)
    {
        if (L == null) return (null, null);
        var w = ToWorld(screen);
        foreach (var s in L.Stages)
        {
            if (!s.R.Contains(w)) continue;
            foreach (var r in s.Rows) if (r.R.Contains(w)) return (r.Id, null);
            if (s.Header.Contains(w)) return ("stage:" + s.S.Id, null);
            return (null, null);
        }
        foreach (var m in L.Mods.Values) if (m.R.Contains(w)) return (m.M.Id, null);
        // dashed relations: loops, links and exits are worth a tooltip
        var tol = 6 / zoom;
        foreach (var route in L.Flow)
        {
            if (route.Kind is "handoff" or "via") continue;
            for (int i = 0; i + 1 < route.Pts.Count; i++)
                if (NearSegment(w, route.Pts[i], route.Pts[i + 1], tol)) return (null, route);
        }
        return (null, null);
    }

    static bool NearSegment(Point p, Point a, Point b, double tol)
    {
        var minX = Math.Min(a.X, b.X) - tol; var maxX = Math.Max(a.X, b.X) + tol;
        var minY = Math.Min(a.Y, b.Y) - tol; var maxY = Math.Max(a.Y, b.Y) + tol;
        return p.X >= minX && p.X <= maxX && p.Y >= minY && p.Y <= maxY;
    }

    void SetHover(string? id, Route? route)
    {
        if (id == hoverId && route == hoverRoute) return;
        hoverId = id;
        hoverRoute = route;
        if (id != null && !glow.ContainsKey(id)) glow[id] = 0;
        ProtectedCursor = InputSystemCursor.Create(id != null || route != null || hoverMark ? InputSystemCursorShape.Hand : InputSystemCursorShape.Arrow);
        tip.IsOpen = false;
        tipTimer.Stop();
        tipFor = id ?? route?.Label;
        if (tipFor != null) tipTimer.Start();
        StartRendering();
    }

    (Rect R, Action<Point> Open, string? Tip, int Priority)? HitMark(Point screen)
    {
        (Rect R, Action<Point> Open, string? Tip, int Priority)? best = null;
        foreach (var m in marks)
            if (m.R.Contains(screen) && (best == null || m.Priority >= best.Value.Priority))
                best = m;
        return best;
    }

    void ShowTip()
    {
        if (data == null || L == null || tipFor == null) return;
        string? text = null;
        if (hoverMarkTip != null && tipFor == "mark:" + hoverMarkTip)
            text = hoverMarkTip;
        else if (hoverRoute != null)
        {
            var kind = hoverRoute.Kind switch { "loop" => Tr.T("legend-loop"), "link" => Tr.T("run-jump"), "exit" => Tr.T("graph-exit"), _ => "" };
            text = Tr.T("graph-text", ("kind", kind), ("label", hoverRoute.Label)) + (string.IsNullOrEmpty(hoverRoute.How) ? "" : $"\n{MapData.HowShown(hoverRoute.How)}");
        }
        else if (hoverId != null && data.ById.TryGetValue(hoverId, out var n))
            text = $"{n.Id} {n.Title}\n{n.What}" + RunTip(n.Id) + BoundaryTip(n.Id);
        else if (hoverId != null && data.ModById.TryGetValue(hoverId, out var m))
        {
            var evidenceCount = RunOverlay.Evidence(data, m.Id).Count;
            text = Tr.T("graph-used-by", ("name", m.Name), ("kind", m.Kind), ("what", m.What), ("count", data.Users[m.Id].Count)) +
                (evidenceCount > 0 ? Tr.T("graph-run-evidence-attached-see", ("evidenceCount", evidenceCount)) : "");
        }
        else if (hoverId != null && hoverId.StartsWith("stage:") && data.StageById.TryGetValue(hoverId[6..], out var s))
            text = $"{s.Id} {s.Name}\n{s.Where}\n{s.States}" + (host.Unreviewed.Contains(s.Id) ? Tr.T("graph-draft-worked-out-from") : "") + Tr.T("graph-click-select-whole-stage");
        if (string.IsNullOrWhiteSpace(text)) return;
        tip.Content = new TextBlock { Text = text.Trim(), TextWrapping = TextWrapping.Wrap, MaxWidth = 380 };
        tip.IsOpen = true;
    }

    string RunTip(string id)
    {
        if (!runs.TryGetValue(id, out var run)) return "";
        var lines = new List<string>();
        if (run.Status is { } status && RunOverlay.Label(status).Length > 0) lines.Add(Tr.T("graph-state") + RunOverlay.Label(status));
        if (run.Failed is { } failed)
        {
            var failedCount = run.Checks.GroupBy(c => c.Key).Select(g => g.Last()).Count(c => c.Result != "通过");
            lines.Add(Tr.T("graph-review", ("resultLabel", RunOverlay.ResultLabel(failed.Result)), ("checkLabel", RunOverlay.CheckLabel(failed.Key)), ("reason", failed.Reason)) +
                (failedCount > 1 ? Tr.T("graph-not-passed-in-all", ("failedCount", failedCount)) : ""));
        }
        if (run.Claims.Count > 0) lines.Add(Tr.T("details-claimed-agent-says") + string.Join(Tr.T("list-sep"), run.Claims.Distinct()));
        if (!string.IsNullOrEmpty(run.Progress)) lines.Add(Tr.T("details-latest-progress-agent-says") + run.Progress);
        if (run.Test is { } test) lines.Add(RunOverlay.TestLabel(test) + (test == "stale" ? Tr.T("graph-code-changed-so-old") : ""));
        if (run.Questions.Count > 0) lines.Add(Tr.T("graph-click-question-mark-answer", ("count", run.Questions.Count)));
        return lines.Count == 0 ? "" : "\n\n" + string.Join("\n", lines);
    }

    // ------------------------------------------------------------------ pointer and keyboard

    void OnPointerMoved(object sender, PointerRoutedEventArgs e)
    {
        var p = e.GetCurrentPoint(canvas);
        if (pressed)
        {
            var dx = p.Position.X - downAt.X;
            var dy = p.Position.Y - downAt.Y;
            if (!panning && Math.Abs(dx) + Math.Abs(dy) > 4)
            {
                panning = true;
                ProtectedCursor = InputSystemCursor.Create(selecting ? InputSystemCursorShape.Cross : InputSystemCursorShape.SizeAll);
                tip.IsOpen = false;
            }
            if (panning)
            {
                if (selecting)
                {
                    selectionEnd = p.Position;
                    canvas.Invalidate();
                    return;
                }
                animStart = -1;
                Moved();
                camX = panX0 - dx / zoom;
                camY = panY0 - dy / zoom;
                canvas.Invalidate();
            }
            return;
        }
        var hitMark = HitMark(p.Position);
        var overMark = hitMark != null;
        var markTip = hitMark?.Tip;
        var (id, route) = HitTest(p.Position);
        var markChanged = overMark != hoverMark || markTip != hoverMarkTip;
        hoverMark = overMark;
        hoverMarkTip = markTip;
        SetHover(id, route);
        if (markChanged)
        {
            ProtectedCursor = InputSystemCursor.Create(id != null || route != null || overMark ? InputSystemCursorShape.Hand : InputSystemCursorShape.Arrow);
            if (overMark && markTip != null)
            {
                tip.IsOpen = false;
                tipTimer.Stop();
                tipFor = "mark:" + markTip;
                tipTimer.Start();
            }
            else if (tipFor != null && tipFor.StartsWith("mark:", StringComparison.Ordinal))
            {
                tip.IsOpen = false;
                tipTimer.Stop();
                tipFor = id ?? route?.Label;
                if (tipFor != null) tipTimer.Start();
            }
        }
    }

    void OnPointerPressed(object sender, PointerRoutedEventArgs e)
    {
        var p = e.GetCurrentPoint(canvas);
        Focus(FocusState.Programmatic);
        if (p.Properties.IsRightButtonPressed) return;
        if (e.Pointer.PointerDeviceType == PointerDeviceType.Touch) return;      // touch pans through manipulation
        pressed = true;
        panning = false;
        downAt = p.Position;
        selecting = RunOverlay.Preview == null && e.KeyModifiers.HasFlag(VirtualKeyModifiers.Shift);
        selectionEnd = downAt;
        (panX0, panY0) = (camX, camY);
        canvas.CapturePointer(e.Pointer);
        tip.IsOpen = false;
        tipTimer.Stop();
    }

    void OnPointerReleased(object sender, PointerRoutedEventArgs e)
    {
        var p = e.GetCurrentPoint(canvas);
        if (!pressed) return;                         // a right or middle button, or touch: not a click
        var wasPan = panning;
        var box = selecting && panning;
        pressed = panning = selecting = false;
        canvas.ReleasePointerCapture(e.Pointer);
        ProtectedCursor = null;
        if (box)
        {
            SelectBox(p.Position, e.KeyModifiers.HasFlag(VirtualKeyModifiers.Control));
            canvas.Invalidate();
            return;
        }
        if (wasPan) return;
        if (HitMark(p.Position) is { } mark) { mark.Open(p.Position); return; }
        var mods = e.KeyModifiers;
        var (id, _) = HitTest(p.Position);
        Click(id, mods.HasFlag(VirtualKeyModifiers.Shift), mods.HasFlag(VirtualKeyModifiers.Control));
    }

    void Click(string? id, bool shift, bool ctrl)
    {
        if (data == null) return;
        if (id == null) { if (!shift && !ctrl) host.ClearSelection(); return; }
        if (id.StartsWith("stage:"))
        {
            var s = data.StageById[id[6..]];
            var ids = s.Nodes.Select(n => n.Id).ToList();
            host.Select(ctrl ? host.Sel.Concat(ids) : ids, focus: ids.FirstOrDefault());
            return;
        }
        host.ClickItem(id, shift, ctrl);
    }

    void OnDoubleTapped(object sender, DoubleTappedRoutedEventArgs e)
    {
        var at = e.GetPosition(canvas);
        if (HitMark(at) != null) return;
        var (id, _) = HitTest(at);
        if (id == null) Fit();
        else host.Enter(id);
    }

    void OnRightTapped(object sender, RightTappedRoutedEventArgs e)
    {
        var at = e.GetPosition(canvas);
        var (id, _) = HitTest(at);
        if (id == null || id.StartsWith("stage:")) return;
        if (!host.SelSet.Contains(id)) host.Select(new[] { id }, focus: id);
        host.OpenMenu(id, canvas, at);
        e.Handled = true;
    }

    void OnWheel(object sender, PointerRoutedEventArgs e)
    {
        var p = e.GetCurrentPoint(canvas);
        var delta = p.Properties.MouseWheelDelta;
        var ctrl = e.KeyModifiers.HasFlag(VirtualKeyModifiers.Control);
        if (ctrl)
        {
            var target = (animStart >= 0 ? toZ : zoom) * Math.Pow(1.0015, delta);
            ZoomTo(target, p.Position, Motion.Fast);
        }
        else
        {
            animStart = -1;
            var horizontal = p.Properties.IsHorizontalMouseWheel || e.KeyModifiers.HasFlag(VirtualKeyModifiers.Shift);
            Moved();
            if (horizontal) camX += (p.Properties.IsHorizontalMouseWheel ? delta : -delta) / zoom * 0.8;
            else camY -= delta / zoom * 0.8;
            canvas.Invalidate();
        }
        e.Handled = true;
    }

    void OnManipulation(object sender, ManipulationDeltaRoutedEventArgs e)
    {
        if (e.PointerDeviceType != PointerDeviceType.Touch) return;
        animStart = -1;
        var c = e.Position;
        var wx = camX + c.X / zoom;
        var wy = camY + c.Y / zoom;
        zoom = Math.Clamp(zoom * e.Delta.Scale, 0.15, 2.5);
        Moved();
        camX = wx - c.X / zoom - e.Delta.Translation.X / zoom;
        camY = wy - c.Y / zoom - e.Delta.Translation.Y / zoom;
        ZoomChanged?.Invoke(zoom);
        canvas.Invalidate();
    }

    protected override void OnKeyDown(KeyRoutedEventArgs e)
    {
        if (!HandleKey(e)) base.OnKeyDown(e);
    }

    /// <summary>Arrow keys, Space, Enter, + / - / 0 on the map. Returns true when the key was used.</summary>
    public bool HandleKey(KeyRoutedEventArgs e)
    {
        if (data == null || L == null || e.Handled) return false;
        var shift = InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Shift).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);
        var ctrl = InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Control).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);
        string? cur = host.FocusId ?? host.Sel.FirstOrDefault();
        string? next = null;
        switch (e.Key)
        {
            case VirtualKey.Up: next = Neighbour(cur, 0, -1); break;
            case VirtualKey.Down: next = Neighbour(cur, 0, 1); break;
            case VirtualKey.Left: next = Neighbour(cur, -1, 0); break;
            case VirtualKey.Right: next = Neighbour(cur, 1, 0); break;
            case VirtualKey.Space:
                if (cur != null) { if (ctrl) host.ClickItem(cur, false, true); else host.Select(new[] { cur }, focus: cur); }
                e.Handled = true; return true;
            case VirtualKey.Enter:
                if (cur != null) host.Enter(cur);
                e.Handled = true; return true;
            case VirtualKey.Add: case (VirtualKey)187: ZoomBy(1.25); e.Handled = true; return true;
            case VirtualKey.Subtract: case (VirtualKey)189: ZoomBy(0.8); e.Handled = true; return true;
            case VirtualKey.Number0: case VirtualKey.NumberPad0: case VirtualKey.Home: Fit(); e.Handled = true; return true;
            default: return false;
        }
        e.Handled = true;
        if (next == null) return true;
        if (ctrl && !shift) host.SetFocusId(next);
        else host.ClickItem(next, shift, false);
        Reveal(next);
        if (FocusState == FocusState.Unfocused) Focus(FocusState.Keyboard);
        return true;
    }

    string? Neighbour(string? id, int dx, int dy)
    {
        if (L == null || data == null) return null;
        if (id == null) return L.Stages.FirstOrDefault()?.Rows.FirstOrDefault()?.Id;
        if (L.Rows.TryGetValue(id, out var row))
        {
            var s = row.Stage;
            if (dy != 0)
            {
                var i = row.Index + dy;
                if (i >= 0 && i < s.Rows.Count) return s.Rows[i].Id;
                if (dy > 0)
                {
                    var below = L.Stages.FirstOrDefault(x => x.Band == s.Band + 1 && x.Col == s.Col) ?? L.Stages.FirstOrDefault(x => x.Band == s.Band + 1);
                    if (below != null) return below.Rows.FirstOrDefault()?.Id;
                    return L.Mods.Values.OrderBy(m => Math.Abs(m.Dock - s.Col)).ThenBy(m => m.R.Y).ThenBy(m => m.R.X).FirstOrDefault()?.M.Id;
                }
                var above = L.Stages.FirstOrDefault(x => x.Band == s.Band - 1 && x.Col == s.Col);
                return above?.Rows.LastOrDefault()?.Id;
            }
            var side = L.Stages.FirstOrDefault(x => x.Band == s.Band && x.Col == s.Col + dx);
            if (side == null || side.Rows.Count == 0) return null;
            return side.Rows.OrderBy(r => Math.Abs(r.Cy - row.Cy)).First().Id;
        }
        if (L.Mods.TryGetValue(id, out var mb))
        {
            var c = new Point(mb.Cx + dx * (GraphLayout.ModW + 1), mb.R.Y + GraphLayout.ModH / 2 + dy * (GraphLayout.ModH + 1));
            var hit = L.Mods.Values.FirstOrDefault(m => m.R.Contains(c));
            if (hit != null) return hit.M.Id;
            if (dy < 0)
            {
                var col = L.Stages.Where(s => s.Col == mb.Dock).OrderByDescending(s => s.Band).FirstOrDefault();
                return col?.Rows.LastOrDefault()?.Id;
            }
            if (dx != 0)
                return L.Mods.Values.Where(m => dx > 0 ? m.R.X > mb.R.X + 1 : m.R.X < mb.R.X - 1)
                    .OrderBy(m => Math.Abs(m.R.X - mb.R.X)).ThenBy(m => Math.Abs(m.R.Y - mb.R.Y)).FirstOrDefault()?.M.Id;
        }
        return null;
    }

    // ------------------------------------------------------------------ drawing helpers

    /// <summary>A rectangle to draw in. Far enough out, a box can be smaller than its own margins, and Rect refuses a negative size.</summary>
    static Rect Area(double x, double y, double width, double height) => new(x, y, Math.Max(0, width), Math.Max(0, height));

    readonly Dictionary<(float, int, bool, bool), CanvasTextFormat> formats = new();

    CanvasTextFormat Fmt(float size, int weight = 400, bool center = false, bool wrap = false)
    {
        size = MathF.Round(size * 2) / 2;
        var key = (size, weight, center, wrap);
        if (!formats.TryGetValue(key, out var f))
        {
            f = new CanvasTextFormat
            {
                FontFamily = "Segoe UI Variable Text",
                FontSize = size,
                LocaleName = Kit.Language,
                FontWeight = new Windows.UI.Text.FontWeight { Weight = (ushort)weight },
                WordWrapping = wrap ? CanvasWordWrapping.Wrap : CanvasWordWrapping.NoWrap,
                TrimmingGranularity = CanvasTextTrimmingGranularity.Character,
                TrimmingSign = CanvasTrimmingSign.Ellipsis,
                HorizontalAlignment = center ? CanvasHorizontalAlignment.Center : CanvasHorizontalAlignment.Left,
                VerticalAlignment = CanvasVerticalAlignment.Center,
                Options = CanvasDrawTextOptions.EnableColorFont,
            };
            formats[key] = f;
        }
        return f;
    }

    // icons come in several sizes per frame (modules, step states, marks): one format per half point
    readonly Dictionary<float, CanvasTextFormat> iconFormats = new();
    CanvasTextFormat IconFmt(float size)
    {
        size = MathF.Round(size * 2) / 2;
        if (!iconFormats.TryGetValue(size, out var f))
            iconFormats[size] = f = new CanvasTextFormat { FontFamily = "Segoe Fluent Icons", FontSize = size, HorizontalAlignment = CanvasHorizontalAlignment.Center, VerticalAlignment = CanvasVerticalAlignment.Center };
        return f;
    }

    readonly Dictionary<(string, float, int), float> widths = new();

    float TextWidth(ICanvasResourceCreator rc, string text, float size, int weight = 400)
    {
        var key = (text, MathF.Round(size * 2) / 2, weight);
        if (widths.TryGetValue(key, out var w)) return w;
        using var layout = new CanvasTextLayout(rc, text, Fmt(size, weight), 2000, 100);
        w = (float)layout.LayoutBounds.Width;
        if (widths.Count > 4000) widths.Clear();
        widths[key] = w;
        return w;
    }

    static readonly CanvasStrokeStyle Dash = new() { CustomDashStyle = new[] { 3f, 2.5f }, DashCap = CanvasCapStyle.Round, StartCap = CanvasCapStyle.Round, EndCap = CanvasCapStyle.Round };
    static readonly CanvasStrokeStyle Round = new() { StartCap = CanvasCapStyle.Round, EndCap = CanvasCapStyle.Round, LineJoin = CanvasLineJoin.Round };

    /// <summary>
    /// Whether any part of a line can be in view. A path is a native object, and after enough of them .NET stops everything
    /// for a full collection. Drawing the lines nobody can see caused most of the pauses while dragging a large map.
    /// </summary>
    bool InView(Route r)
    {
        double left = double.MaxValue, top = double.MaxValue, right = double.MinValue, bottom = double.MinValue;
        foreach (var p in r.Pts)
        {
            left = Math.Min(left, p.X);
            top = Math.Min(top, p.Y);
            right = Math.Max(right, p.X);
            bottom = Math.Max(bottom, p.Y);
        }
        // Room for the line's width, its rounded corners and its arrowheads.
        const double margin = 40;
        return SX(right) > -margin && SY(bottom) > -margin && SX(left) < ActualWidth + margin && SY(top) < ActualHeight + margin;
    }

    void DrawRoute(CanvasDrawingSession ds, Route r, Color color, float width, bool dashed, float radius = 9)
    {
        if (r.Pts.Count < 2 || !InView(r)) return;
        var pts = r.Pts.Select(p => new Vector2(SX(p.X), SY(p.Y))).ToList();
        if (pts.Count == 2) ds.DrawLine(pts[0], pts[1], color, width, dashed ? Dash : Round);
        else DrawPath(ds, pts, color, width, dashed, radius);
        var size = 4.5f + width;
        if (r.ArrowEnd) Arrow(ds, pts[^2], pts[^1], color, size);
        if (r.ArrowStart) Arrow(ds, pts[1], pts[0], color, size);
    }

    void DrawPath(CanvasDrawingSession ds, List<Vector2> pts, Color color, float width, bool dashed, float radius)
    {
        using var pb = new CanvasPathBuilder(ds);
        pb.BeginFigure(pts[0]);
        for (int i = 1; i < pts.Count; i++)
        {
            if (i == pts.Count - 1) { pb.AddLine(pts[i]); break; }
            var a = pts[i - 1]; var p = pts[i]; var b = pts[i + 1];
            var d1 = Vector2.Distance(a, p); var d2 = Vector2.Distance(p, b);
            var rr = Math.Min(radius * (float)Math.Min(1, zoom + 0.2), Math.Min(d1, d2) / 2);
            if (rr < 0.5) { pb.AddLine(p); continue; }
            pb.AddLine(p + Vector2.Normalize(a - p) * rr);
            pb.AddQuadraticBezier(p, p + Vector2.Normalize(b - p) * rr);
        }
        pb.EndFigure(CanvasFigureLoop.Open);
        using var geo = CanvasGeometry.CreatePath(pb);
        ds.DrawGeometry(geo, color, width, dashed ? Dash : Round);
    }

    // Every arrowhead is this shape, turned, sized and moved into place. Its tip is at the origin and it points right.
    CanvasGeometry? arrowhead;

    void Arrow(CanvasDrawingSession ds, Vector2 from, Vector2 tip, Color color, float size)
    {
        var dir = tip - from;
        if (dir.LengthSquared() < 0.01f) return;
        arrowhead ??= CanvasGeometry.CreatePolygon(canvas, [Vector2.Zero, new(-1.35f, 0.75f), new(-1.35f, -0.75f)]);
        var before = ds.Transform;
        ds.Transform = Matrix3x2.CreateScale(size) * Matrix3x2.CreateRotation(MathF.Atan2(dir.Y, dir.X)) * Matrix3x2.CreateTranslation(tip) * before;
        ds.FillGeometry(arrowhead, color);
        ds.Transform = before;
    }

    Rect Pill(CanvasDrawingSession ds, string text, Vector2 at, Color fg, Color bg, Color stroke, float size, bool wrap = false, float maxW = 140, bool hang = false)
    {
        if (string.IsNullOrEmpty(text)) return default;
        var full = TextWidth(ds, text, size);
        float w, h;
        if (wrap && full > maxW)
        {
            using var layout = new CanvasTextLayout(ds, text, Fmt(size, 400, true, true), maxW, 400);
            w = (float)Math.Min(maxW, layout.LayoutBounds.Width);
            h = (float)Math.Min(layout.LayoutBounds.Height, size * 1.4f * 5) + 7;
        }
        else
        {
            w = Math.Min(full, maxW);
            h = size * 1.45f + 6;
        }
        var y = hang ? at.Y : at.Y - h / 2;
        var rect = Area(at.X - w / 2 - 7, y, w + 14, h);
        var rad = h > 24 ? 7f : h / 2;
        ds.FillRoundedRectangle(rect, rad, rad, bg);
        ds.DrawRoundedRectangle(rect, rad, rad, stroke, 1);
        ds.DrawText(text, Area(rect.X + 7, rect.Y + 2, rect.Width - 14, rect.Height - 4), fg, Fmt(size, 400, true, wrap && full > maxW));
        return rect;
    }

    // ------------------------------------------------------------------ drawing

    string? drawProblem;

    /// <summary>
    /// Win2D cannot start another picture after an exception leaves this handler, so the map would stay as it is until the
    /// program is started again. A picture that fails ends normally instead, and the next one starts fresh. A lost graphics
    /// device is the exception: Win2D must see that to set up drawing again.
    /// </summary>
    void OnCanvasDraw(CanvasControl sender, CanvasDrawEventArgs args)
    {
        try
        {
            OnDraw(sender, args);
            drawProblem = null;
        }
        catch (Exception e) when (!sender.Device.IsDeviceLost(e.HResult))
        {
            // Pointer movement draws the map many times a second, so the same problem is reported once until a picture succeeds.
            if (drawProblem == e.Message) return;
            drawProblem = e.Message;
            App.Problem(e);
        }
    }

    void OnDraw(CanvasControl sender, CanvasDrawEventArgs args)
    {
        var ds = args.DrawingSession;
        marks.Clear();
        callouts.Clear();
        if (data == null || L == null) { halo.Show([], pal.Accent); return; }
        halo.Show(running.Where(L.Rows.ContainsKey).Select(id => (id, S(L.Rows[id].R))), pal.Accent);
        DrawDots(ds);
        ds.TextAntialiasing = CanvasTextAntialiasing.Grayscale;
        var preview = RunOverlay.Preview;
        var hl = preview ?? host.Highlight;          // preview takes focus while open; else trace / search
        var sel = host.SelSet;
        var focus = new HashSet<string>(sel);        // items whose relations are drawn
        if (hoverId != null && !hoverId.StartsWith("stage:")) focus.Add(hoverId);
        float Dim(string id) => hl == null || hl.Contains(id) || (preview == null && sel.Contains(id)) ? 1f : 1f - 0.68f * dimT;
        var z = (float)zoom;
        var view = Viewport;
        bool Visible(Rect r) { var s = S(r); return s.Right > -40 && s.Bottom > -40 && s.Left < view.Width + 40 && s.Top < view.Height + 40; }

        // dock outlines for the interface band
        foreach (var (col, rect) in L.DockRects)
        {
            if (!Visible(rect)) continue;
            var r = S(rect);
            ds.DrawRoundedRectangle(r, 8, 8, pal.Divider, 1, Dash);
            if (col == GraphLayout.UnlinkedDock && L.DockTitles.Count > 0)
                ds.DrawText(L.DockTitles[0], Area(r.X + 2, r.Y - 22, r.Width, 18), pal.Text3, Fmt(Math.Clamp(12 * z, 11, 12.5f)));
        }

        // flow between stages under the cards' edges
        foreach (var r in L.Flow)
        {
            if (r.Kind == "via") continue;
            var dim = Math.Min(Dim(r.Source), r.Target.Length > 0 ? Dim(r.Target) : 1);
            var lit = focus.Contains(r.Source) || focus.Contains(r.Target) || hoverRoute == r;
            var (color, width) = r.Kind switch
            {
                "handoff" => (pal.LineStrong, 2.2f),
                "loop" => (pal.Loop, lit ? 2f : 1.4f),
                "link" => (pal.Link, lit ? 2f : 1.4f),
                "exit" => (pal.Exit, 1.4f),
                _ => (pal.Line, 1.2f),
            };
            if (r.Kind == "handoff" && L.StageById.TryGetValue(r.Source, out var sa) && L.StageById.TryGetValue(r.Target, out var sb))
                dim = Math.Max(DimStage(sa, Dim), DimStage(sb, Dim));
            DrawRoute(ds, r, Palette.Fade(color, dim), width * (float)Math.Clamp(zoom + 0.25, 0.7, 1.2), r.Dashed);
        }

        // interface relations: only for what is in focus, unless every line is asked for
        var tracing = preview == null && host.TraceDir != null && host.Highlight != null;
        foreach (var ((step, mid), r) in L.Uses)
        {
            bool lit = (preview != null && preview.Contains(step) && preview.Contains(mid)) ||
                focus.Contains(step) || focus.Contains(mid) ||
                (tracing && hl!.Contains(step) && hl.Contains(mid) && (sel.Contains(step) || sel.Contains(mid) || host.Traced.ContainsKey(step) && host.Traced.ContainsKey(mid)));
            if (!lit && !AllEdges) continue;
            var color = pal.HowColor(r.How ?? "用");
            if (!lit) color = Palette.Fade(pal.Line, 0.55f * Math.Min(Dim(step), Dim(mid)));
            DrawRoute(ds, r, color, lit ? 1.8f : 1f, r.How == "配置");
        }

        // band titles: the subtitle only where the whole line fits over the first column, so no line in the next gap crosses it
        foreach (var b in L.Bands)
        {
            var x = SX(b.At.X); var y = SY(b.At.Y);
            var tsize = BandTitleSize;
            var tw = TextWidth(ds, b.Title, tsize, 600);
            ds.FillRectangle(Area(x - 2, y, tw + 4, tsize * 1.6), Palette.A(pal.Card, 255));
            ds.DrawText(b.Title, Area(x, y, 400, tsize * 1.6), pal.Text2, Fmt(tsize, 600));
            if (z > 0.45 && !string.IsNullOrEmpty(b.Sub))
            {
                var ssize = Math.Clamp(12 * z, 11, 13);
                var sw = TextWidth(ds, b.Sub, ssize);
                if (tw + 10 + sw <= GraphLayout.CardW * z)
                {
                    ds.FillRectangle(Area(x + tw + 8, y, sw + 4, tsize * 1.6), Palette.A(pal.Card, 255));
                    ds.DrawText(b.Sub, Area(x + tw + 10, y, 500, tsize * 1.6), pal.Text3, Fmt(ssize));
                }
            }
        }
        // stage cards
        foreach (var s in L.Stages)
        {
            if (!Visible(s.R)) continue;
            DrawStage(ds, s, sel, hl, Dim);
        }

        // modules
        foreach (var m in L.Mods.Values)
        {
            if (!Visible(m.R)) continue;
            DrawModule(ds, m, sel, Dim);
        }
        foreach (var r in L.Flow.Where(r => r.Kind == "via"))
        {
            var lit = focus.Contains(r.Source) || focus.Contains(r.Target);
            if (r.Far && !lit && !AllEdges) continue;
            DrawRoute(ds, r, Palette.Fade(lit ? pal.LineStrong : pal.Line, Math.Min(Dim(r.Source), Dim(r.Target))), lit ? 1.6f : 1.1f, true);
        }

        // map proposals waiting for a decision, dashed, over the cards they change
        DrawProposals(ds);
        if (preview == null && data.Signals is { } signals) DrawSignals(ds, signals);
        if (selecting && panning)
        {
            var box = SelectionBounds(selectionEnd);
            ds.FillRectangle(box, Palette.A(pal.AccentText, 38));
            ds.DrawRectangle(box, pal.AccentText, 1.5f);
        }
        foreach (var (row, text) in callouts)
            Pill(ds, text, new Vector2((float)(row.X + row.Width / 2), (float)row.Bottom + 3), pal.Text1, pal.CardRaised, pal.CardStroke,
                Math.Clamp(11 * z, MinIdText, 12), wrap: true, maxW: (float)Math.Max(160, row.Width - 16), hang: true);

        // labels on top of everything: handoffs always, the rest when lit
        // Labels shown under a card stack downwards, so two links in focus at one card do not cover each other.
        var under = new Dictionary<StageBox, float>();
        foreach (var r in L.Flow)
        {
            var lit = focus.Contains(r.Source) || focus.Contains(r.Target) || hoverRoute == r;
            if (string.IsNullOrEmpty(r.Label)) continue;
            var at = new Vector2(SX(r.LabelAt.X), SY(r.LabelAt.Y));
            var size = Math.Clamp(11.5f * z, MinIdText, 12.5f);
            if (r.Kind == "handoff")
            {
                var gap = (float)(GraphLayout.Gap * z) - 18;
                if (gap >= 44 || lit) Pill(ds, r.Label, at, pal.Text2, pal.CardRaised, pal.CardStroke, Math.Clamp(11 * z, MinIdText, 12), wrap: true, maxW: Math.Max(44, Math.Min(150, gap)), hang: true);
            }
            else if (r.Kind == "exit" && z > 0.4)
                Pill(ds, r.Label, at, pal.Exit, pal.CardRaised, Palette.Fade(pal.Exit, 0.5f), size);
            else if ((r.Kind is "loop" or "link") && (lit || z > 0.6))
            {
                // say what the relation is; only a loop gets the ↺ that marks going back
                var name = string.IsNullOrEmpty(r.Label) ? (r.Kind == "loop" ? Tr.T("legend-loop") : Tr.T("graph-link")) : r.Label!;
                var text = r.Kind == "loop" ? "↺ " + name : name;
                var fg = r.Kind == "loop" ? pal.Loop : pal.Link;
                var stroke = Palette.Fade(fg, 0.5f);
                if (r.Beside)
                {
                    // An arc on a card's left edge: the label sits left of the arc, in the free margin or gap, and never on
                    // the steps. Where it does not fit there it shows only while the arc is in focus, under the card.
                    var w = TextWidth(ds, text, size) + 14;
                    if (w <= r.Room * z) Pill(ds, text, new Vector2(at.X - w / 2, at.Y), fg, pal.CardRaised, stroke, size);
                    else if (lit && L.Rows.TryGetValue(r.Source, out var from))
                    {
                        var card = S(from.Stage.R);
                        var maxW = (float)Math.Max(60, card.Width - 14);
                        var shown = Math.Min(w - 14, maxW);
                        var top = under.TryGetValue(from.Stage, out var next) ? next : (float)card.Bottom + 6;
                        var drawn = Pill(ds, text, new Vector2((float)card.X + shown / 2 + 7, top), fg, pal.CardRaised, stroke, size, wrap: true, maxW: maxW, hang: true);
                        under[from.Stage] = (float)drawn.Bottom + 4;
                    }
                }
                // In a gap between columns the label stays inside the gap, wrapping when it is in focus.
                else if (r.Gutter)
                    Pill(ds, text, at, fg, pal.CardRaised, stroke, size, wrap: lit, maxW: Math.Max(40, (float)(GraphLayout.Gap * z) - 30));
                else Pill(ds, text, at, fg, pal.CardRaised, stroke, size, wrap: lit, maxW: lit ? 300 : 140);
            }
            else if (r.Kind == "via" && lit && z > 0.5)
                Pill(ds, r.Label, at, pal.Text2, pal.CardRaised, pal.CardStroke, Math.Clamp(10.5f * z, MinIdText, 11.5f));
        }
        if (zoom >= 0.5 && focus.Count <= 3)
        {
            // A label on a line into the docks stays under the interface band's title and above the module it reaches.
            var usesSize = Math.Clamp(10.5f * z, MinIdText, 11.5f);
            var half = (usesSize * 1.45f + 6) / 2;
            var band = L.Bands.FirstOrDefault(b => b.Title == Tr.T("layout-interface-modules"));
            var floor = band == null ? float.MinValue : SY(band.At.Y) + BandTitleSize * 1.6f + half + 2;
            foreach (var ((step, mid), r) in L.Uses)
            {
                Vector2 at;
                if (focus.Contains(mid)) at = new Vector2(SX(r.Pts[0].X) + 13 * z + 6, SY(r.Pts[0].Y) - 9);
                else if (focus.Contains(step))
                {
                    var y = Math.Max(SY(r.LabelAt.Y) - 9, floor);
                    if (L.Mods.TryGetValue(mid, out var target) && y > SY(target.R.Top) - half - 2) continue;
                    at = new Vector2(SX(r.LabelAt.X), y);
                }
                else continue;
                var c = pal.HowColor(r.How ?? "用");
                Pill(ds, MapData.HowShown(r.How ?? "用"), at, c, pal.CardRaised, Palette.Fade(c, 0.5f), usesSize);
            }
        }

        // keyboard focus ring
        if (FocusState == FocusState.Keyboard && host.FocusId is { } fid)
        {
            Rect? fr = L.Rows.TryGetValue(fid, out var row) ? row.R : L.Mods.TryGetValue(fid, out var mb) ? mb.R : null;
            if (fr != null)
            {
                var r = S(fr.Value);
                r = Area(r.X - 3, r.Y - 3, r.Width + 6, r.Height + 6);
                ds.DrawRoundedRectangle(r, 7, 7, pal.Focus, 2);
            }
        }
        DrawLegend(ds);
    }

    CanvasImageBrush? dots;
    Color dotColor;

    /// <summary>A quiet dot grid, so the canvas reads as a surface of its own. One repeating tile fills it in a single call.</summary>
    void DrawDots(CanvasDrawingSession ds)
    {
        const float tile = 24;
        var color = Palette.Fade(pal.Text3, pal.Dark ? 0.30f : 0.34f);
        if (dots == null || dotColor != color)
        {
            dots?.Dispose();
            dotColor = color;
            using var image = new CanvasRenderTarget(canvas, tile, tile);
            using (var draw = image.CreateDrawingSession())
            {
                draw.Clear(Microsoft.UI.Colors.Transparent);
                draw.FillCircle(tile / 2, tile / 2, 1.1f, color);
            }
            dots = new CanvasImageBrush(canvas, image) { ExtendX = CanvasEdgeBehavior.Wrap, ExtendY = CanvasEdgeBehavior.Wrap };
        }
        // It spreads out instead of crowding when zoomed far out.
        var scale = (float)zoom;
        while (scale < 0.75f) scale *= 2;
        var step = tile * scale;
        dots.Transform = Matrix3x2.CreateScale(scale) *
            Matrix3x2.CreateTranslation((float)(-camX * zoom % step), (float)(-camY * zoom % step));
        ds.FillRectangle(0, 0, (float)ActualWidth, (float)ActualHeight, dots);
    }

    static float DimStage(StageBox s, Func<string, float> dim) => s.Rows.Count == 0 ? 1 : s.Rows.Max(r => dim(r.Id));

    void DrawStage(CanvasDrawingSession ds, StageBox s, HashSet<string> sel, HashSet<string>? hl, Func<string, float> Dim)
    {
        var z = (float)zoom;
        var r = S(s.R);
        var stageDim = DimStage(s, Dim);
        var lane = pal.LaneColor(s.Slot);
        var radius = Math.Clamp(8 * z, 4, 8);
        ds.FillRoundedRectangle(r, radius, radius, Palette.Fade(pal.Card, Math.Max(stageDim, 0.55f)));
        ds.DrawRoundedRectangle(r, radius, radius, Palette.Fade(pal.CardStroke, stageDim), 1);
        var head = S(s.Header);
        var headHover = hoverId == "stage:" + s.S.Id;
        if (headHover) ds.FillRoundedRectangle(Area(head.X + 3, head.Y + 3, head.Width - 6, head.Height - 6), 5, 5, pal.SubtleHover);
        // lane colour: a pill at the left of the header
        ds.FillRoundedRectangle(Area(head.X + 6 * z, head.Y + 13 * z, Math.Max(3, 3.5 * z), 34 * z), 2, 2, Palette.Fade(lane, stageDim));
        var tsize = Math.Clamp(15 * z, 12, 17);
        var subSize = Math.Clamp(11.5f * z, MinIdText, 12.5f);
        // A header too short for its name's line at the floor size leaves the name out; everything else is drawn as usual.
        var lineH = tsize * 1.45f;
        if (head.Height >= lineH)
        {
            bool twoLines = head.Height >= tsize * 1.45 + subSize * 1.4 + 10;
            var top = twoLines ? head.Y + Math.Max(6, (head.Height - lineH - subSize * 1.4) / 2 - 1) : head.Y + (head.Height - lineH) / 2;
            var tx = head.X + 18 * z;
            // stage id chip
            // The id in the chip keeps the ids' floor, and the chip grows with it.
            var chipPx = Math.Max(MinIdText, tsize * 0.82f);
            var chipH = Math.Max(tsize * 1.3f, chipPx * 1.4f);
            var chip = Area(tx, top + (lineH - chipH) / 2, Math.Max(tsize * 1.7f, chipPx * 2.1f), chipH);
            ds.FillRoundedRectangle(chip, 4, 4, Palette.Fade(pal.LaneSoftColor(s.Slot), stageDim));
            ds.DrawText(s.S.Id, chip, Palette.Fade(lane, stageDim), Fmt(chipPx, 700, true));
            tx = chip.Right + 8;
            ds.DrawText(s.S.Name, Area(tx, top, Math.Max(10, head.Right - tx - 8), lineH), Palette.Fade(pal.Text1, stageDim), Fmt(tsize, 600));
            if (twoLines)
            {
                var laneLabel = data!.LaneName(data.LaneOf(s.S.Lane));
                var sub = Tr.Current == "ar"
                    ? Tr.Data(laneLabel) + " · " + Tr.RtlPhrase(Tr.T("todo-steps", ("count", s.S.Nodes.Count)))
                    : Tr.T("graph-text-2", ("laneLabel", laneLabel), ("count", s.S.Nodes.Count));
                sub += (s.S.Parallel ? Tr.T("graph-parallel") : "") + (string.IsNullOrEmpty(s.S.Tag) ? "" : $" · {s.S.Tag}") +
                    (host.Unreviewed.Contains(s.S.Id) ? Tr.T("graph-draft-not-reviewed-yet") : "");
                ds.DrawText(sub, Area(head.X + 18 * z, top + lineH, head.Width - 26 * z, subSize * 1.4), Palette.Fade(pal.Text3, stageDim), Fmt(subSize));
            }
        }
        ds.DrawLine((float)head.X + 1, (float)head.Bottom, (float)head.Right - 1, (float)head.Bottom, Palette.Fade(pal.Divider, stageDim), 1);

        // group labels
        foreach (var (text, gr) in s.Groups)
        {
            var g = S(gr);
            if (g.Height >= MinIdText * 1.3f)
                ds.DrawText(text, Area(g.X + 36 * z, g.Y + 2, g.Width - 44 * z, g.Height - 2), Palette.Fade(pal.Text3, stageDim), Fmt(Math.Clamp(11.5f * z, MinIdText, 12), 600));
        }

        // the rail through the steps
        var railX = (float)(r.X + 22 * z);
        if (!s.S.Parallel && s.Rows.Count > 1)
            ds.DrawLine(railX, SY(s.Rows[0].Cy), railX, SY(s.Rows[^1].Cy), Palette.Fade(Palette.Mix(pal.Divider, lane, 0.45f), stageDim), Math.Max(1.5f, 2f * z));
        else if (s.S.Parallel && s.Rows.Count > 1)
        {
            ds.DrawLine(railX - 3 * z, SY(s.Rows[0].Cy), railX - 3 * z, SY(s.Rows[^1].Cy), Palette.Fade(pal.Divider, stageDim), 1.2f);
            ds.DrawLine(railX + 3 * z, SY(s.Rows[0].Cy), railX + 3 * z, SY(s.Rows[^1].Cy), Palette.Fade(pal.Divider, stageDim), 1.2f);
        }

        foreach (var row in s.Rows) DrawRow(ds, row, lane, sel, Dim(row.Id), railX);
    }

    void DrawRow(CanvasDrawingSession ds, RowBox row, Color lane, HashSet<string> sel, float dim, float railX)
    {
        var z = (float)zoom;
        var r = S(row.R);
        var inner = Area(r.X + 4, r.Y + 1.5, r.Width - 8, Math.Max(1, r.Height - 3));
        var selected = sel.Contains(row.Id);
        var traced = host.Traced.TryGetValue(row.Id, out var hops);
        var match = host.Matches?.Contains(row.Id) == true;
        runs.TryGetValue(row.Id, out var run);
        var state = run?.Kind;
        var tone = state != null ? RunOverlay.Tone(state, pal.Dark) : pal.Accent;
        glow.TryGetValue(row.Id, out var g);
        var radius = Math.Clamp(5 * z, 3, 5);
        var previewed = RunOverlay.Preview?.Contains(row.Id) == true;
        if (state != null) ds.FillRoundedRectangle(inner, radius, radius, Palette.Fade(Palette.A(tone, (byte)(pal.Dark ? 0x38 : 0x26)), dim));
        if (selected) ds.FillRoundedRectangle(inner, radius, radius, pal.AccentSoft);
        else if (previewed) ds.FillRoundedRectangle(inner, radius, radius, Palette.Fade(pal.AccentFaint, 1.8f));
        else if (traced) ds.FillRoundedRectangle(inner, radius, radius, Palette.Fade(pal.AccentFaint, 1.4f));
        else if (match) ds.FillRoundedRectangle(inner, radius, radius, pal.AccentFaint);
        if (g > 0) ds.FillRoundedRectangle(inner, radius, radius, Palette.Fade(pal.SubtleHover, g * 1.6f));
        if (state != null) ds.DrawRoundedRectangle(inner, radius, radius, Palette.Fade(tone, dim), state is "failed" or "undetermined" or "returned" ? 2f : 1.2f);
        if (outlineFades.TryGetValue(row.Id, out var outline))
        {
            // Marks differ by line as well as colour: changed outside the plan is a heavy solid line, changed as planned a solid
            // line, planned but untouched a dashed one. They fade in and out instead of appearing at once.
            var mark = MarkStroke(outline.Kind);
            ds.DrawRoundedRectangle(Area(inner.X - 2, inner.Y - 1, inner.Width + 4, inner.Height + 2), radius, radius,
                Palette.Fade(mark.Color, outline.Value), mark.Width, mark.Style);
        }
        if (selected) ds.FillRoundedRectangle(Area(inner.X, inner.Y + inner.Height * 0.25, 3, inner.Height * 0.5), 1.5f, 1.5f, pal.Accent);
        if (run != null && (run.Claims.Count > 0 || !string.IsNullOrEmpty(run.Progress)) && (selected || hoverId == row.Id))
            callouts.Add((r, string.Join("\n", new[]
            {
                run.Claims.Count > 0 ? Tr.T("details-claimed-agent-says") + string.Join(Tr.T("list-sep"), run.Claims.Distinct()) : "",
                string.IsNullOrEmpty(run.Progress) ? "" : (run.Claims.Count > 0 ? Tr.T("graph-progress") : Tr.T("graph-progress-agent-says")) + run.Progress,
            }.Where(s => s.Length > 0))));

        var data = this.data!;
        var n = data.ById[row.Id];
        // rail dot
        var dotR = Math.Clamp(4.2f * z, 2.2f, 5f);
        var cy = (float)(r.Y + r.Height / 2);
        var dotColor = selected || traced ? pal.Accent : lane;
        ds.FillCircle(railX, cy, dotR + 1.6f, pal.Card);
        ds.FillCircle(railX, cy, dotR, Palette.Fade(dotColor, dim));
        if (data.Recent.Contains(row.Id)) ds.DrawCircle(railX, cy, dotR + 3, Palette.Fade(pal.Ok, dim), 1.3f);

        if (r.Height < 9) return;
        var textPx = Math.Clamp(13 * z, MinStepText, 14);
        bool overview = r.Height < textPx * 1.25f;
        var idPx = Math.Clamp(11.5f * z, MinIdText, 12.5f);
        var x = railX + 13 * z;
        var idColor = Palette.Fade(selected ? pal.AccentText : pal.Text2, dim);
        if (r.Height >= idPx * 1.15f) ds.DrawText(row.Id, Area(x, r.Y, 40 * Math.Max(z, 0.8f), r.Height), idColor, Fmt(idPx, 600));
        var tx = x + Math.Max(36 * z, TextWidth(ds, row.Id, idPx, 600) + 7);
        // Size the name first. Long names keep at least four ideographs' worth of room.
        var titleWidth = TextWidth(ds, n.Title, textPx, selected ? 600 : 400);
        var rightEdge = (float)r.Right - 8;
        var titleEnd = tx + (overview ? 0 : Math.Min(titleWidth + 3, 4 * textPx)) + 6;
        var space = Math.Max(0, rightEdge - titleEnd);
        var runCount = (state != null ? 1 : 0) + (run?.Questions.Count > 0 ? 1 : 0)
            + (!overview && run?.Test != null ? 1 : 0)
            + (!overview && run != null && (run.Claims.Count > 0 || !string.IsNullOrEmpty(run.Progress)) ? 1 : 0);
        var hasRequirement = requirementFades.TryGetValue(row.Id, out var fade) && fade.Kind != null;
        var count = runCount + (hasRequirement ? 1 : 0);
        var dotSpace = changed.Contains(row.Id) ? 2 * Math.Clamp(3.4f * z, 2.4f, 3.6f) + 4 : 0;
        var hopLabel = traced && !overview ? (host.TraceDir == "up" ? $"↑{hops}" : $"↓{hops}") : null;
        var hopWidth = hopLabel != null ? TextWidth(ds, hopLabel, MinIdText, 600) + 10 : 0;
        var hopSpace = hopLabel != null ? hopWidth + 6 : 0;
        var tailSpace = dotSpace + hopSpace;
        var normalIcon = overview ? Math.Clamp(11 * z, 8, 12) : 18f;
        var icon = Math.Clamp((space - tailSpace) / Math.Max(1, count) - 4, 8, normalIcon);
        // Once the compact marks fit, share the surplus among their labels. Otherwise keep the run marks first.
        var allFit = space + 0.5f >= count * (icon + 4) + tailSpace;
        var reserved = allFit ? tailSpace : 0;
        var runLimit = titleEnd + reserved + (hasRequirement && allFit ? icon + 4 : 0);
        var right = DrawRunMarks(ds, row.Id, run, state, tone, cy, rightEdge, runLimit, dim, overview, icon, runCount);
        right = DrawRequirementMark(ds, row.Id, cy, right, titleEnd + reserved, dim, overview, icon);
        right = DrawChangedMark(ds, row.Id, cy, right, titleEnd + (allFit ? hopSpace : 0), dim, overview);
        if (overview) return;

        // trailing: hop count when traced, then interface badges
        // Normally the hop fits its reservation. On a crowded row it may use space back to the name start.
        if (hopLabel != null && right - hopWidth >= tx)
        {
            var br = Area(right - hopWidth, cy - 9, hopWidth, 18);
            ds.FillRoundedRectangle(br, 9, 9, pal.Accent);
            ds.DrawText(hopLabel, br, pal.OnAccent, Fmt(MinIdText, 600, true));
            right -= hopSpace;
        }
        if (z >= 0.62)
        {
            var links = data.LinksOf(row.Id).Where(kv => !L!.Hubs.Contains(kv.Key))
                .OrderBy(kv => Array.IndexOf(MapData.HowOrder, kv.Value.How)).ToList();
            var bsize = Math.Clamp(10.5f * z, MinIdText, 11.5f);
            int shown = 0;
            foreach (var (mid, info) in links)
            {
                if (!L!.Mods.TryGetValue(mid, out var mb)) continue;
                if (shown == 2 && links.Count > 3)
                {
                    var more = $"+{links.Count - 2}";
                    var mw = TextWidth(ds, more, bsize) + 8;
                    if (right - mw < Math.Max(titleEnd, tx + 60)) break;
                    ds.DrawText(more, Area(right - mw, r.Y, mw, r.Height), Palette.Fade(pal.Text3, dim), Fmt(bsize, 400, true));
                    right -= mw + 3;
                    break;
                }
                var text = mb.Short;
                var w = TextWidth(ds, text, bsize) + 16;
                if (right - w < Math.Max(titleEnd, tx + 60)) break;
                var br = Area(right - w, cy - 9 * Math.Min(1, z + 0.1f), w, 18 * Math.Min(1, z + 0.1f));
                var hc = pal.HowColor(info.How);
                ds.FillRoundedRectangle(br, 4, 4, Palette.Fade(pal.Subtle, dim * 2));
                ds.DrawRoundedRectangle(br, 4, 4, Palette.Fade(hc, 0.55f * dim), 1, info.How == "配置" ? Dash : null);
                ds.FillCircle((float)br.X + 6, cy, 2.4f, Palette.Fade(hc, dim));
                ds.DrawText(text, Area(br.X + 10, br.Y, br.Width - 12, br.Height), Palette.Fade(pal.Text2, dim), Fmt(bsize));
                right -= (float)w + 4;
                shown++;
            }
        }
        var nameRoom = right - tx - 2;
        if (nameRoom <= 0) return;
        var live = run == null ? "" : string.Join(" · ", new[]
        {
            run.Claims.Count > 0 ? Tr.T("details-claimed-agent-says") + string.Join(Tr.T("list-sep"), run.Claims.Distinct()) : "",
            string.IsNullOrEmpty(run.Progress) ? "" : (run.Claims.Count > 0 ? Tr.T("graph-progress") : Tr.T("graph-progress-agent-says")) + run.Progress,
        }.Where(s => s.Length > 0));
        // The progress line has its own row only when both lines fit at their floor sizes.
        if (live.Length > 0 && r.Height >= textPx * 1.3f + MinIdText * 1.45f)
        {
            var titleH = Math.Max(11.5, r.Height * 0.52);
            ds.DrawText(n.Title, Area(tx, r.Y + 1, nameRoom, titleH), Palette.Fade(pal.Text1, dim), Fmt(Math.Min(textPx, 12.5f), selected ? 600 : 400));
            ds.DrawText(live, Area(tx, r.Y + titleH, nameRoom, Math.Max(8, r.Height - titleH - 1)), Palette.Fade(pal.AccentText, dim), Fmt(MinIdText));
        }
        else ds.DrawText(n.Title, Area(tx, r.Y, nameRoom, r.Height), Palette.Fade(pal.Text1, dim), Fmt(textPx, selected ? 600 : 400));
    }

    /// <summary>
    /// "有改动": a green dot, with the words when there is room. Clicking it opens the changes page on this step.
    /// </summary>
    float DrawChangedMark(CanvasDrawingSession ds, string id, float cy, float right, float tx, float dim, bool overview)
    {
        if (!changed.Contains(id)) return right;
        var z = (float)zoom;
        var green = Palette.Fade(pal.Ok, dim);
        var tip = Tr.T("graph-step-has-uncommitted-changes");
        var size = Math.Clamp(10.5f * z, MinIdText, 11.5f);
        var w = TextWidth(ds, Tr.T("graph-changed"), size) + 20;
        if (overview || z < 0.55 || right - w < tx)
        {
            var r = Math.Clamp(3.4f * z, 2.4f, 3.6f);
            if (right - 2 * r < tx) return right;
            ds.FillCircle(right - r, cy, r, green);
            marks.Add((Area(right - 2 * r - 3, cy - r - 3, 2 * r + 6, 2 * r + 6), _ => host.ShowChanges(id), $"{id} · {tip}", 2));
            return right - 2 * r - 4;
        }
        var br = Area(right - w, cy - 9, w, 18);
        ds.FillRoundedRectangle(br, 9, 9, Palette.Fade(Palette.A(pal.Ok, (byte)(pal.Dark ? 0x33 : 0x1F)), dim));
        ds.FillCircle((float)br.X + 8, cy, 3f, green);
        ds.DrawText(Tr.T("graph-changed"), Area(br.X + 14, br.Y, w - 15, br.Height), Palette.Fade(pal.Text1, dim), Fmt(size));
        marks.Add((br, _ => host.ShowChanges(id), $"{id} · {tip}", 2));
        return right - (float)w - 4;
    }

    /// <summary>
    /// A step's marks from the right edge: its state as icon and word (读取、改动、待验收、退回、不通过), open questions (click to
    /// answer), the bound tests' colour and an agent's claim. Returns where the rest of the row may end.
    /// </summary>
    float DrawRunMarks(CanvasDrawingSession ds, string id, StepRun? run, string? state, Color tone, float cy, float right, float left, float dim, bool overview, float h, int remaining)
    {
        if (run == null) return right;
        var z = (float)zoom;
        var size = Math.Clamp(10.5f * z, MinIdText, 11.5f);
        var on = Palette.Fade(pal.OnAccent, dim);
        // Reserve an icon for each remaining mark before expanding this one into words.
        float LabelFloor() => right - left >= remaining * (h + 4) - 4 ? left + (remaining - 1) * (h + 4) : float.PositiveInfinity;
        if (state != null && right - left >= h)
        {
            var label = RunOverlay.Label(state);
            var words = !overview && z >= 0.55;
            var w = h + (words ? TextWidth(ds, label, size, 600) + 5 : 0);
            if (right - w < LabelFloor()) { words = false; w = h; }
            var br = Area(right - w, cy - h / 2, w, h);
            ds.FillRoundedRectangle(br, h / 2, h / 2, Palette.Fade(tone, dim));
            ds.DrawText(RunOverlay.Glyph(state), Area(br.X, br.Y, h, h), on, IconFmt(h * 0.6f));
            if (words) ds.DrawText(label, Area(br.X + h - 3, br.Y, w - h + 2, h), on, Fmt(size, 600));
            right -= w + 4;
            remaining--;
        }
        if (run.Questions.Count > 0 && right - left >= h)
        {
            var count = !overview && run.Questions.Count > 1 ? run.Questions.Count.ToString() : "";
            var w = h + (count.Length > 0 ? TextWidth(ds, count, size, 600) + 3 : 0);
            if (right - w < LabelFloor()) { count = ""; w = h; }
            var br = Area(right - w, cy - h / 2, w, h);
            ds.FillRoundedRectangle(br, h / 2, h / 2, Palette.Fade(RunOverlay.Tone("question", pal.Dark), dim));
            ds.DrawText("\uE9CE", Area(br.X, br.Y, h, h), on, IconFmt(h * 0.6f));
            if (count.Length > 0) ds.DrawText(count, Area(br.X + h - 3, br.Y, w - h + 2, h), on, Fmt(size, 600));
            marks.Add((br, at => OpenQuestions(id, at), Tr.T("graph-click-answer", ("id", id), ("count", run.Questions.Count)), 3));
            right -= w + 4;
            remaining--;
        }
        if (overview) return right;
        if (run.Test is { } test && right - left >= h)
        {
            var c = RunOverlay.Tone(test, pal.Dark);
            var staleLabel = test == "stale" && z >= 0.6 ? Tr.T("graph-expired") : "";
            var w = h + (staleLabel.Length > 0 ? TextWidth(ds, staleLabel, size, 600) + 5 : 0);
            if (right - w < LabelFloor()) { staleLabel = ""; w = h; }
            var br = Area(right - w, cy - h / 2, w, h);
            ds.FillRoundedRectangle(br, h / 2, h / 2, Palette.Fade(Palette.A(c, 0x30), dim));
            ds.DrawRoundedRectangle(br, h / 2, h / 2, Palette.Fade(c, dim), 1.2f, test == "stale" ? Dash : null);
            ds.DrawText(RunOverlay.TestGlyph(test), Area(br.X, br.Y, h, h), Palette.Fade(c, dim), IconFmt(h * 0.55f));
            if (staleLabel.Length > 0) ds.DrawText(staleLabel, Area(br.X + h - 3, br.Y, w - h + 2, h), Palette.Fade(c, dim), Fmt(size, 600));
            right -= w + 4;
            remaining--;
        }
        if (right - left >= h && (run.Claims.Count > 0 || !string.IsNullOrEmpty(run.Progress)))
        {
            var glyph = run.Claims.Count > 0 ? "\uE77B" : "\uE8BD";
            ds.DrawText(glyph, Area(right - h, cy - h / 2, h, h), Palette.Fade(pal.AccentText, dim), IconFmt(h * 0.7f));
            right -= h + 2;
        }
        return right;
    }

    void OpenQuestions(string id, Point at)
    {
        if (data == null || !runs.TryGetValue(id, out var run) || run.Questions.Count == 0) return;
        var panel = new StackPanel { Spacing = 24 };
        panel.Children.Add(Res.Text(Tr.T("graph-open-questions", ("id", Tr.Data(id)), ("title", Tr.Data(data.Title(id)))), "AppBodyStrongTextBlockStyle", ui: true));
        foreach (var (q, task) in run.Questions) panel.Children.Add(RunPanels.Question(() => host.Data, q, task, ActualTheme));
        Pop(panel, at);
    }

    void OpenProposal(ActivityEvent proposal, TaskActivity? task, Point at) =>
        Pop(RunPanels.Proposal(() => host.Data, proposal, task, ActualTheme, items =>
        {
            _ = host.AddBaskets(items);
        }), at);

    void Pop(FrameworkElement content, Point at)
    {
        content.Width = 380;
        content.FlowDirection = Tr.Direction;
        var flyout = new Flyout { Content = new ScrollViewer { Content = content, MaxHeight = 540, HorizontalScrollMode = ScrollMode.Disabled } };
        flyout.ShowAt(canvas, new Microsoft.UI.Xaml.Controls.Primitives.FlyoutShowOptions { Position = at });
    }

    void Mark(Rect screen, ActivityEvent proposal, TaskActivity? task, string? tip = null, int priority = 2) =>
        marks.Add((screen, at => OpenProposal(proposal, task, at), tip, priority));

    string ProposalTip(ActivityEvent p, TaskActivity? task, IReadOnlyList<ProposalItem> items, ProposalItem i, int issues)
    {
        var name = RunOverlay.Text(p.Data, "proposal");
        var ver = RunOverlay.ProposalVersion(p);
        var who = p.SelfReport ? Tr.T("panels-agent-says", ("agent", p.Agent)) : p.Agent;
        var lines = new List<string>
        {
            Tr.T("graph-map-difference-proposal-waiting", ("name", name)) + (ver > 0 ? Tr.T("graph-version", ("ver", ver)) : "") +
                (task != null ? Tr.T("panels-task", ("of", TaskNames.Of(task.Id))) : "") + (RunOverlay.HasProposalDraft(p.Id) ? Tr.T("graph-with-unapproved-edits") : ""),
            Tr.T("panels-text-2", ("key", i.Key), ("describe", RunOverlay.Describe(i))),
        };
        var detail = RunOverlay.ProposalDetail(i);
        if (detail.Length > 0) lines.Add(detail);
        lines.Add(Tr.T("graph-submitted-by", ("who", who)));
        if (issues > 0) lines.Add(Tr.T("graph-fix-before-can-be", ("issues", issues)));
        else lines.Add(Tr.T("graph-click-edit-approve-or"));
        return string.Join("\n", lines);
    }

    /// <summary>
    /// Proposed map changes, dashed: a new step as a card under its stage, a new module under the interface band, a retired
    /// step framed and struck through, a changed flow as a line between its ends. Each opens its proposal for review.
    /// </summary>
    void DrawProposals(CanvasDrawingSession ds)
    {
        if (data == null || L == null || proposals.Count == 0) return;
        var z = (float)zoom;
        var c = RunOverlay.Tone("proposal", pal.Dark);
        var warn = RunOverlay.Tone("returned", pal.Dark);
        var size = Math.Clamp(12 * z, MinIdText, 13.5f);
        var below = new Dictionary<string, int>();
        var placed = new Dictionary<string, Rect>();
        var issueCounts = new Dictionary<string, int>(StringComparer.Ordinal);
        foreach (var (p, task, items) in proposals)
            issueCounts[p.Id] = task == null ? RunOverlay.Validate(data, items).Count : 0;
        var extraBottom = 0;
        foreach (var (p, task, items) in proposals)
            foreach (var i in items)
            {
                if (i.Id == null) continue;
                var issues = issueCounts.GetValueOrDefault(p.Id);
                var tip = ProposalTip(p, task, items, i, issues);
                if (i.Op == "add_step")
                {
                    if (RunOverlay.Field(i, "stage") is { } stage && L.StageById.TryGetValue(stage, out var sb))
                    {
                        var k = below.GetValueOrDefault(stage);
                        below[stage] = k + 1;
                        var world = Area(sb.R.X, sb.R.Bottom + 10 + k * (GraphLayout.RowH + 8), GraphLayout.CardW, GraphLayout.RowH);
                        placed[i.Id] = world;
                        var sr = S(world);
                        var stroke = issues > 0 ? warn : c;
                        ds.FillRoundedRectangle(sr, 8, 8, Palette.Fade(pal.CardRaised, 0.95f));
                        ds.DrawRoundedRectangle(sr, 8, 8, stroke, 1.6f, Dash);
                        ds.DrawText($"+ {i.Id}  {RunOverlay.Field(i, "title")}", Area(sr.X + 10, sr.Y, Math.Max(10, sr.Width - 20), sr.Height), stroke, Fmt(size, 600));
                        Mark(sr, p, task, tip, priority: 2);
                    }
                    else
                    {
                        var world = Area(GraphLayout.Margin + extraBottom++ * (GraphLayout.ModW + GraphLayout.ModGapX),
                            L.Bounds.Bottom - GraphLayout.Margin + 8, GraphLayout.ModW, GraphLayout.ModH);
                        placed[i.Id] = world;
                        var sr = S(world);
                        ds.FillRoundedRectangle(sr, 8, 8, Palette.Fade(pal.CardRaised, 0.95f));
                        ds.DrawRoundedRectangle(sr, 8, 8, warn, 1.6f, Dash);
                        ds.DrawText($"+ {i.Id}  {RunOverlay.Field(i, "title")}", Area(sr.X + 8, sr.Y + 2, Math.Max(10, sr.Width - 14), sr.Height / 2), warn, Fmt(size, 600));
                        ds.DrawText(Tr.T("graph-new-step-invalid-stage"), Area(sr.X + 8, sr.Y + sr.Height / 2, Math.Max(10, sr.Width - 14), sr.Height / 2 - 2), Palette.Fade(warn, 0.85f), Fmt(size * 0.9f));
                        Mark(sr, p, task, tip, priority: 2);
                    }
                }
                else if (i.Op == "add_module")
                {
                    var world = Area(GraphLayout.Margin + extraBottom++ * (GraphLayout.ModW + GraphLayout.ModGapX),
                        L.Bounds.Bottom - GraphLayout.Margin + 8, GraphLayout.ModW, GraphLayout.ModH);
                    placed[i.Id] = world;
                    var sr = S(world);
                    var stroke = issues > 0 ? warn : c;
                    ds.FillRoundedRectangle(sr, 8, 8, Palette.Fade(pal.CardRaised, 0.95f));
                    ds.DrawRoundedRectangle(sr, 8, 8, stroke, 1.6f, Dash);
                    ds.DrawText($"+ {RunOverlay.Field(i, "name") ?? i.Id}", Area(sr.X + 8, sr.Y + 2, Math.Max(10, sr.Width - 14), sr.Height / 2), stroke, Fmt(size, 600));
                    ds.DrawText(Tr.T("graph-new-interface", ("id", i.Id)), Area(sr.X + 8, sr.Y + sr.Height / 2, Math.Max(10, sr.Width - 14), sr.Height / 2 - 2), Palette.Fade(stroke, 0.8f), Fmt(size * 0.9f));
                    Mark(sr, p, task, tip, priority: 2);
                }
            }
        foreach (var (p, task, items) in proposals)
            foreach (var i in items)
            {
                var issues = issueCounts.GetValueOrDefault(p.Id);
                var tip = ProposalTip(p, task, items, i, issues);
                if (i.Op == "retire" && i.Id != null && L.Rows.TryGetValue(i.Id, out var row))
                {
                    var sr = S(row.R);
                    var box = Area(sr.X + 2, sr.Y + 1, Math.Max(1, sr.Width - 4), Math.Max(1, sr.Height - 2));
                    var mid = (float)(box.Y + box.Height / 2);
                    var stroke = issues > 0 ? warn : c;
                    ds.DrawRoundedRectangle(box, 4, 4, stroke, 1.6f, Dash);
                    ds.DrawLine((float)box.X + 6, mid, (float)box.Right - 6, mid, stroke, 1.6f);
                    var pr = Pill(ds, Tr.T("graph-retired-moved", ("field", RunOverlay.Field(i, "destination"))), new Vector2((float)box.Right - 70, (float)box.Bottom + 2), stroke, pal.CardRaised, stroke, size * 0.9f, hang: true);
                    Mark(box, p, task, tip, priority: 1);
                    if (pr.Width > 0) Mark(pr, p, task, tip, priority: 2);
                }
                else if (i.Op == "flow" && RunOverlay.Field(i, "from") is { } source)
                {
                    var group = RunOverlay.Field(i, "group");
                    if (group == "handoff")
                    {
                        if (!L.StageById.TryGetValue(source, out var sb)) continue;
                        var stroke = issues > 0 ? warn : c;
                        var nextMain = L.Stages.Where(s => s.Band == 0 && s.Col > sb.Col).OrderBy(s => s.Col).FirstOrDefault();
                        if (nextMain != null)
                        {
                            var hy = sb.Header.Y + 24;
                            var hRoute = new Route { Kind = "proposal", Source = source, Target = nextMain.S.Id };
                            hRoute.Pts.AddRange(new[] { new Point(sb.R.Right, hy), new Point(nextMain.R.Left, hy) });
                            DrawRoute(ds, hRoute, stroke, 2.2f, true);
                        }
                        var head = S(sb.Header);
                        var at = nextMain != null
                            ? new Vector2((SX(sb.R.Right) + SX(nextMain.R.Left)) / 2, SY(sb.Header.Y + 24) + 14)
                            : new Vector2((float)head.Right + 12, (float)(head.Y + head.Height / 2));
                        var pr = Pill(ds, Tr.T("graph-handoff-becomes", ("field", RunOverlay.Field(i, "label"))), at, stroke, pal.CardRaised, stroke, size * 0.9f, wrap: true, maxW: 150, hang: nextMain != null);
                        if (pr.Width > 0) Mark(pr, p, task, tip, priority: 2);
                        continue;
                    }
                    if (RunOverlay.Field(i, "to") is not { } target || Box(source, placed) is not { } a || Box(target, placed) is not { } b) continue;
                    var removing = RunOverlay.Flag(i, "remove");
                    var color = removing || issues > 0 ? warn : c;
                    double x1, y1 = a.Y + a.Height / 2, x2, y2 = b.Y + b.Height / 2, mx;
                    if (Math.Abs(a.X - b.X) < 1)
                    {
                        x1 = a.X; x2 = b.X; mx = a.X - 28;
                    }
                    else
                    {
                        x1 = a.Right; x2 = b.X;
                        if (x2 < x1) (x1, x2) = (a.X, b.Right);
                        mx = (x1 + x2) / 2;
                    }
                    var route = new Route { Kind = "proposal", Source = source, Target = target };
                    route.Pts.AddRange(new[] { new Point(x1, y1), new Point(mx, y1), new Point(mx, y2), new Point(x2, y2) });
                    DrawRoute(ds, route, color, 1.8f, true);
                    var label = (removing ? Tr.T("run-remove") : group == "loops" ? Tr.T("graph-new-loop") : Tr.T("graph-new-jump")) +
                        (RunOverlay.Field(i, "label") is { Length: > 0 } text ? Tr.T("graph-text-3") + text : "");
                    var where = new Vector2(SX(mx), SY((y1 + y2) / 2));
                    var pill = Pill(ds, label, where, color, pal.CardRaised, color, size * 0.9f, wrap: true, maxW: 150);
                    if (pill.Width > 0) Mark(pill, p, task, tip, priority: 2);
                }
            }
    }

    /// <summary>Where an id is drawn in the world: a step row, a module, a proposed card or a stage header.</summary>
    Rect? Box(string id, Dictionary<string, Rect> placed) =>
        L!.Rows.TryGetValue(id, out var row) ? row.R : L.Mods.TryGetValue(id, out var m) ? m.R :
        placed.TryGetValue(id, out var g) ? g : L.StageById.TryGetValue(id, out var s) ? s.Header : null;

    void DrawModule(CanvasDrawingSession ds, ModBox m, HashSet<string> sel, Func<string, float> Dim)
    {
        var z = (float)zoom;
        var r = S(m.R);
        var dim = Dim(m.M.Id);
        var selected = sel.Contains(m.M.Id);
        var traced = host.Traced.TryGetValue(m.M.Id, out var hops);
        glow.TryGetValue(m.M.Id, out var g);
        var radius = Math.Clamp(7 * z, 3, 7);
        var previewed = RunOverlay.Preview?.Contains(m.M.Id) == true;
        var fill = m.Device ? Palette.Mix(pal.Card, pal.SubtleHover, 0.5f) : pal.Card;
        ds.FillRoundedRectangle(r, radius, radius, Palette.Fade(fill, Math.Max(dim, 0.55f)));
        if (selected) ds.FillRoundedRectangle(r, radius, radius, pal.AccentSoft);
        else if (previewed) ds.FillRoundedRectangle(r, radius, radius, Palette.Fade(pal.AccentFaint, 1.8f));
        else if (traced) ds.FillRoundedRectangle(r, radius, radius, Palette.Fade(pal.AccentFaint, 1.4f));
        if (g > 0) ds.FillRoundedRectangle(r, radius, radius, Palette.Fade(pal.SubtleHover, g * 1.6f));
        var stroke = selected ? pal.Accent : previewed || traced ? Palette.Fade(pal.Accent, 0.7f) : Palette.Fade(pal.CardStroke, dim * 1.6f);
        ds.DrawRoundedRectangle(r, radius, radius, stroke, selected ? 1.6f : 1, m.Device ? Dash : null);
        var used = data!.Users[m.M.Id].Count;
        var iconColor = Palette.Fade(used == 0 ? pal.Text3 : pal.AccentText, dim);
        var isz = Math.Clamp(15 * z, 9, 16);
        ds.DrawText(ModulesView.GlyphFor(m.M), Area(r.X + 4, r.Y, 26 * Math.Max(z, 0.6f), r.Height), iconColor, IconFmt(isz));
        var x = r.X + 30 * Math.Max(z, 0.6f);
        var w = r.Right - x - 6;
        // A module's name keeps the step names' floor and its kind the ids'; the second line shows only when both fit at
        // those sizes, and a box too low for even the short name shows its icon alone.
        var nsize = Math.Clamp(12.5f * z, MinStepText, 13.5f);
        var ksize = Math.Clamp(11 * z, MinIdText, 12);
        if (w < 8 || r.Height < ksize * 1.15f) { }
        else if (r.Height >= nsize * 1.3f + ksize * 1.45f + 8 * z)
        {
            ds.DrawText(m.M.Name, Area(x, r.Y + 4 * z, w, r.Height / 2 - 4 * z), Palette.Fade(pal.Text1, dim), Fmt(nsize, 600));
            var farBus = m.M.Via.FirstOrDefault(v => L!.Mods.TryGetValue(v, out var b) && b.Dock != m.Dock);
            var kind = (m.M.Kind ?? "") + (farBus != null ? Tr.T("graph-via", ("short", L!.Mods[farBus].Short)) : used == 0 ? "" : m.Hub ? Tr.T("graph-shared", ("used", used)) : Tr.T("graph-text-4", ("used", used)));
            ds.DrawText(kind, Area(x, r.Y + r.Height / 2, w, r.Height / 2 - 4 * z), Palette.Fade(m.Hub ? pal.AccentText : pal.Text3, dim), Fmt(ksize));
        }
        else ds.DrawText(m.Short, Area(x, r.Y, w, r.Height), Palette.Fade(pal.Text1, dim), Fmt(ksize, 600));
        if (previewed)
            ds.DrawRoundedRectangle(Area(r.X - 3, r.Y - 3, r.Width + 6, r.Height + 6), radius + 2, radius + 2, pal.Accent, 2f, Dash);
        // logs, call traces, serial and CAN captures kept on this module
        var evidence = RunOverlay.Evidence(data, m.M.Id);
        if (z >= 0.45 && evidence.Count > 0)
        {
            var count = evidence.Count.ToString();
            var ew = TextWidth(ds, count, MinIdText, 600) + 22;
            var er = Area(r.X - 4, r.Y - 8, ew, 17);
            ds.FillRoundedRectangle(er, 8.5f, 8.5f, pal.CardRaised);
            ds.DrawRoundedRectangle(er, 8.5f, 8.5f, Palette.Fade(pal.AccentText, dim), 1);
            ds.DrawText("\uE723", Area(er.X + 2, er.Y, 16, 17), Palette.Fade(pal.AccentText, dim), IconFmt(10));
            ds.DrawText(count, Area(er.X + 17, er.Y, ew - 19, 17), Palette.Fade(pal.AccentText, dim), Fmt(MinIdText, 600));
        }
        if (traced)
        {
            var label = host.TraceDir == "up" ? $"↑{hops}" : $"↓{hops}";
            var bw = TextWidth(ds, label, MinIdText, 600) + 10;
            var br = Area(r.Right - bw + 4, r.Y - 8, bw, 17);
            ds.FillRoundedRectangle(br, 8.5f, 8.5f, pal.Accent);
            ds.DrawText(label, br, pal.OnAccent, Fmt(MinIdText, 600, true));
        }
    }

    public double LegendHeight { get; private set; }
    public event Action? LegendHeightChanged;

    void DrawLegend(CanvasDrawingSession ds)
    {
        var items = new (string Text, Color C, bool Dashed)[]
        {
            (Tr.T("graph-receive-read"), pal.HowColor("收"), false), (Tr.T("graph-write"), pal.HowColor("写"), false), (Tr.T("graph-call"), pal.HowColor("用"), false), (Tr.T("graph-configure"), pal.HowColor("配置"), true),
            (Tr.T("legend-loop"), pal.Loop, true),
        };
        const float size = 11.5f;
        var changed = Tr.T("graph-changed-2");
        // A row's line samples, text boxes and backdrop all use the same measured widths.
        // With a docked details pane, even the fully measured legend can need another row.
        var entries = items.Select(i => (i.Text, i.C, i.Dashed, Changed: false, Width: TextWidth(ds, i.Text, size))).ToList();
        entries.Add((changed, pal.Text3, false, true, TextWidth(ds, changed, size)));
        var rows = new List<List<(string Text, Color C, bool Dashed, bool Changed, float Width)>> { new() };
        float total = 12;
        foreach (var item in entries)
        {
            float width = item.Width + (item.Changed ? 30 : 34);
            if (rows[^1].Count > 0 && total + width > ActualWidth - 16)
            {
                rows.Add(new());
                total = 12;
            }
            rows[^1].Add(item);
            total += width;
        }
        float y = (float)ActualHeight - 30 - 30 * (rows.Count - 1);
        var extra = DrawRunLegend(ds, size, y - 32);
        var height = ActualHeight - y + 6 + (extra ? 32 : 0);
        if (height != LegendHeight)
        {
            LegendHeight = height;
            DispatcherQueue.TryEnqueue(() => LegendHeightChanged?.Invoke());
        }
        foreach (var row in rows)
        {
            float x = 16;
            var box = Area(x - 8, y - 6, row.Sum(i => i.Width + (i.Changed ? 30 : 34)) + 12, 26);
            ds.FillRoundedRectangle(box, 8, 8, Palette.Fade(pal.CardRaised, 0.92f));
            ds.DrawRoundedRectangle(box, 8, 8, pal.CardStroke, 1);
            foreach (var (text, c, dashed, isChanged, tw) in row)
            {
                if (isChanged)
                {
                    ds.FillCircle(x + 8, y + 7, 3.5f, pal.Text3);
                    ds.DrawCircle(x + 8, y + 7, 6.5f, pal.Ok, 1.3f);
                }
                else if (dashed) ds.DrawLine(x + 2, y + 7, x + 20, y + 7, c, 2, Dash);
                else ds.DrawLine(x + 2, y + 7, x + 20, y + 7, c, 2, Round);
                ds.DrawText(text, Area(x + (isChanged ? 20 : 26), y - 3, tw + 8, 20), pal.Text2, Fmt(size));
                x += tw + (isChanged ? 30 : 34);
            }
            y += 30;
        }
    }

    // ------------------------------------------------------------------ marks that come and go

    /// <summary>A mark on a step that fades in when it appears and out when it goes, keeping its look while it fades out.</summary>
    sealed class Fading
    {
        public float Value;
        public float Target = 1;
        public string? Kind;
    }

    // By step: the outline of a preview or a task's comparison, and the requirement badge.
    readonly Dictionary<string, Fading> outlineFades = [], requirementFades = [];
    readonly List<string> faded = [];
    bool fadeQueued;

    /// <summary>Whether each step shows the state of the requirements it belongs to. The person can turn it off.</summary>
    public bool ShowRequirements { get; set; } = true;

    RequirementsState? Requirements() => host.Host.Get<RequirementsState>("requirements");

    /// <summary>
    /// Compares what should be marked with what is drawn, when something that decides it changes (never per frame). With
    /// motion reduced, marks appear and go at once and nothing keeps running.
    /// </summary>
    void SyncFades()
    {
        if (L == null) return;
        var moved = Sync(outlineFades, RunOverlay.Preview?.Where(L.Rows.ContainsKey).Select(id => (id, RunOverlay.Mark(id))));
        var all = ShowRequirements ? Requirements() : null;
        var steps = all?.Steps;
        var focus = host.FocusId;
        var accessible = focus != null && data != null && data.Has(focus) ? $"{focus} {data.Title(focus)}" : Tr.T("nav-graph");
        if (focus != null && steps?.TryGetValue(focus, out var focusedMark) == true)
            accessible += " · " + RequirementTip(focusedMark, all);
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(this, accessible);
        moved |= Sync(requirementFades, steps?.Where(kv => L.Rows.ContainsKey(kv.Key)).Select(kv => (kv.Key, (string?)kv.Value.State)));
        if (!moved) return;
        if (!Motion.Enabled) { canvas.Invalidate(); return; }
        if (fadeQueued) return;
        fadeQueued = true;
        DispatcherQueue.TryEnqueue(() => { fadeQueued = false; StartRendering(); });
    }

    bool Sync(Dictionary<string, Fading> fades, IEnumerable<(string Id, string? Kind)>? wanted)
    {
        var moved = false;
        var want = new HashSet<string>();
        foreach (var (id, kind) in wanted ?? [])
        {
            want.Add(id);
            if (!fades.TryGetValue(id, out var f)) { fades[id] = new Fading { Value = Motion.Enabled ? 0 : 1, Kind = kind }; moved = true; }
            else if (f.Target != 1 || f.Kind != kind || (!Motion.Enabled && f.Value != 1))
            {
                f.Target = 1;
                f.Kind = kind;
                if (!Motion.Enabled) f.Value = 1;
                moved = true;
            }
        }
        faded.Clear();
        foreach (var (id, f) in fades)
            if (!want.Contains(id))
            {
                if (!Motion.Enabled) faded.Add(id);
                else if (f.Target != 0) { f.Target = 0; moved = true; }
            }
        foreach (var id in faded) fades.Remove(id);
        return moved || faded.Count > 0;
    }

    /// <summary>Moves every fade one frame on. Returns whether any is still moving.</summary>
    bool StepFades(float dt) => Step(outlineFades, dt) | Step(requirementFades, dt);

    bool Step(Dictionary<string, Fading> fades, float dt)
    {
        var busy = false;
        faded.Clear();
        foreach (var (id, f) in fades)
        {
            if (!Motion.Enabled) f.Value = f.Target;
            else f.Value += Math.Sign(f.Target - f.Value) * Math.Min(Math.Abs(f.Target - f.Value), dt / (float)Motion.Normal);
            if (Math.Abs(f.Value - f.Target) < 0.01f)
            {
                f.Value = f.Target;
                if (f.Target == 0) faded.Add(id);
            }
            else busy = true;
        }
        foreach (var id in faded) fades.Remove(id);
        return busy;
    }

    static readonly string[] RequirementOrder = ["failed", "waiting", "working", "open", "stopped", "reverted", "done"];

    /// <summary>A requirement's state as a short word, an icon and a colour. The full sentence comes from the host. A state this
    /// window does not know is shown as unknown, never as done.</summary>
    internal static (string Label, string Glyph, string? Tone) RequirementLook(string state) => state switch
    {
        "failed" => (Tr.T("graph-not-passed"), "\uE711", "failed"),
        "waiting" => (Tr.T("graph-waiting-for-you"), "\uE77B", "stale"),
        "working" => (Tr.T("tasks-in-progress"), "\uE768", "reading"),
        "open" => (Tr.T("graph-not-dispatched-yet"), "\uE8A5", null),
        "stopped" => (Tr.T("graph-not-finished"), "\uE71A", null),
        "reverted" => (Tr.T("graph-reverted"), "\uE7A7", null),
        "done" => (Tr.T("run-done"), "\uE73E", "green"),
        _ => (Tr.T("graph-state-unknown"), "\uE897", null),
    };

    /// <summary>The requirement's state in full for a tooltip: goal, the host's sentence, version and acceptance count.</summary>
    internal static string RequirementTip(RequirementStep mark, RequirementsState? all)
    {
        var status = all?.Items.FirstOrDefault(r => r.Id == mark.Requirement)?.Status;
        var lines = new List<string> { Tr.T("graph-requirement", ("goal", mark.Goal)), mark.Text };
        if (status != null)
        {
            var detail = new List<string>();
            if (!mark.Text.Contains(Tr.T("graph-version-2", ("version", status.Version)))) detail.Add(Tr.T("graph-version-2", ("version", status.Version)));
            if (status.Passed is { } passed && status.Total > 0) detail.Add(Tr.T("details-item-by-item-review", ("passed", passed), ("total", status.Total)));
            if (detail.Count > 0) lines.Add(string.Join(" · ", detail));
        }
        if (mark.More is > 0) lines.Add(Tr.T("graph-step-also-part", ("more", mark.More)));
        return string.Join("\n", lines);
    }

    /// <summary>
    /// The state of the requirement this step belongs to, as a squared badge so it is not taken for an agent's state. Pointing
    /// at it gives the requirement and the host's sentence; clicking it opens the step's history. Its word goes when the card
    /// is too narrow, and the badge goes when even the icon would cover the step's number.
    /// </summary>
    float DrawRequirementMark(CanvasDrawingSession ds, string id, float cy, float right, float left, float dim, bool overview, float h)
    {
        if (!requirementFades.TryGetValue(id, out var f) || f.Kind == null) return right;
        var (label, glyph, tone) = RequirementLook(f.Kind);
        var z = (float)zoom;
        var size = Math.Clamp(10.5f * z, MinIdText, 11.5f);
        var c = tone == null ? pal.Text3 : RunOverlay.Tone(tone, pal.Dark);
        var a = dim * f.Value;
        var words = !overview && z >= 0.7;
        var w = h + (words ? TextWidth(ds, label, size, 600) + 6 : 0);
        if (words && right - w < left)
        {
            w = right - left - 1;
            words = w >= h + 3 * size;
            if (!words) w = h;
        }
        if (right - w < left) return right;
        var br = Area(right - w, cy - h / 2, w, h);
        ds.FillRoundedRectangle(br, 4, 4, Palette.Fade(Palette.A(c, 0x26), a));
        ds.DrawRoundedRectangle(br, 4, 4, Palette.Fade(c, a), 1.2f);
        ds.DrawText(glyph, Area(br.X, br.Y, h, h), Palette.Fade(c, a), IconFmt(h * 0.55f));
        if (words) ds.DrawText(label, Area(br.X + h - 3, br.Y, w - h + 2, h), Palette.Fade(c, a), Fmt(size, 600));
        // A badge on its way out can no longer be clicked.
        if (ShowRequirements && f.Target > 0 && Requirements() is { } all && all.Steps?.GetValueOrDefault(id) is { } mark)
            marks.Add((br, _ => { host.Select(new[] { id }); host.ShowDetails(); }, RequirementTip(mark, all) + Tr.T("graph-click-see-step-s"), 2));
        return right - w - 4;
    }
    /// <summary>How a marked step is outlined, the same on the map and in its legend: a preview, or one of a task's three marks.</summary>
    (Color Color, float Width, CanvasStrokeStyle? Style) MarkStroke(string? mark) => mark switch
    {
        RunOverlay.MarkExtra => (RunOverlay.Tone("stale", pal.Dark), 3f, null),
        RunOverlay.MarkDone => (pal.Accent, 2f, null),
        _ => (pal.Accent, 2f, Dash),
    };

    /// <summary>A second legend line while agents work on the map: each state's icon and word, tests, proposals and the preview.</summary>
    bool DrawRunLegend(CanvasDrawingSession ds, float size, float y)
    {
        var states = runs.Values.Select(r => r.Kind).OfType<string>().ToHashSet();
        var items = new[] { "reading", "modified", "pending", "returned", "failed", "undetermined" }.Where(states.Contains)
            .Select(s => (Text: RunOverlay.Label(s), Glyph: RunOverlay.Glyph(s), C: RunOverlay.Tone(s, pal.Dark))).ToList();
        if (runs.Values.Any(r => r.Questions.Count > 0)) items.Add((Tr.T("graph-open-questions-2"), "\uE9CE", RunOverlay.Tone("question", pal.Dark)));
        if (runs.Values.Any(r => r.Claims.Count > 0)) items.Add((Tr.T("graph-claimed-agent-says"), "\uE77B", pal.AccentText));
        var tests = runs.Values.Select(r => r.Test).OfType<string>().ToHashSet();
        var testItems = new[] { "green", "red", "stale" }.Where(tests.Contains)
            .Select(t => (Text: RunOverlay.TestLabel(t), Glyph: RunOverlay.TestGlyph(t), C: RunOverlay.Tone(t, pal.Dark), Stale: t == "stale")).ToList();
        // Outlined items: each drawn with the same line as on the map, so the legend tells them apart by line as well as colour.
        var dashed = new List<(string Text, Color C, float W, CanvasStrokeStyle? S)>();
        if (proposals.Count > 0) dashed.Add((Tr.T("graph-proposals-waiting-for-approval"), RunOverlay.Tone("proposal", pal.Dark), 1.5f, Dash));
        if (RunOverlay.Marks is { } marks)
            foreach (var label in new[] { RunOverlay.MarkExtra, RunOverlay.MarkDone, RunOverlay.MarkPlanned }.Where(marks.Values.Contains))
            {
                var (c, w, s) = MarkStroke(label);
                dashed.Add((RunOverlay.MarkLabel(label), c, w, s));
            }
        else if (RunOverlay.Preview != null)
        {
            var (c, w, s) = MarkStroke(null);
            dashed.Add((Tr.T("graph-preview-reach"), c, w, s));
        }
        // A task is named by what it is about; one without a title is just "一个任务", never its id.
        var filter = RunOverlay.Filter == null ? "" : RunOverlay.Filter == RunOverlay.Main ? Tr.T("graph-only-outside-agents-in")
            : TaskNames.Of(RunOverlay.Filter) is var named && named != RunOverlay.Filter ? Tr.T("graph-only-task", ("named", named)) : Tr.T("graph-only-one-task");
        // Requirement states on the steps, by icon, colour and word.
        var reqKinds = new HashSet<string>();
        foreach (var f in requirementFades.Values) if (f.Target > 0 && f.Kind != null) reqKinds.Add(f.Kind);
        foreach (var kind in RequirementOrder.Where(reqKinds.Contains))
        {
            var (label, glyph, tone) = RequirementLook(kind);
            testItems.Add((Tr.T("graph-requirement-2") + label, glyph, tone == null ? pal.Text3 : RunOverlay.Tone(tone, pal.Dark), false));
        }
        if (items.Count == 0 && testItems.Count == 0 && dashed.Count == 0 && filter.Length == 0) return false;
        float x = 16;
        var total = items.Sum(i => TextWidth(ds, i.Text, size) + 32) + testItems.Sum(i => TextWidth(ds, i.Text, size) + 32) +
            dashed.Sum(i => TextWidth(ds, i.Text, size) + 34) + (filter.Length > 0 ? TextWidth(ds, filter, size) + 12 : 0) + 12;
        var box = Area(x - 8, y - 6, total, 26);
        ds.FillRoundedRectangle(box, 8, 8, Palette.Fade(pal.CardRaised, 0.92f));
        ds.DrawRoundedRectangle(box, 8, 8, pal.CardStroke, 1);
        foreach (var (text, glyph, c) in items)
        {
            var tw = TextWidth(ds, text, size);
            ds.FillCircle(x + 8, y + 7, 8, c);
            ds.DrawText(glyph, Area(x, y - 1, 16, 16), pal.OnAccent, IconFmt(9.5f));
            ds.DrawText(text, Area(x + 20, y - 3, tw + 8, 20), pal.Text2, Fmt(size));
            x += tw + 32;
        }
        foreach (var (text, glyph, c, stale) in testItems)
        {
            var tw = TextWidth(ds, text, size);
            var r = Area(x, y - 1, 16, 16);
            ds.FillRoundedRectangle(r, 8, 8, Palette.A(c, 0x30));
            ds.DrawRoundedRectangle(r, 8, 8, c, 1.2f, stale ? Dash : null);
            ds.DrawText(glyph, r, c, IconFmt(9));
            ds.DrawText(text, Area(x + 20, y - 3, tw + 8, 20), pal.Text2, Fmt(size));
            x += tw + 32;
        }
        foreach (var (text, c, w, s) in dashed)
        {
            var tw = TextWidth(ds, text, size);
            ds.DrawRoundedRectangle(Area(x + 1, y + 1, 18, 12), 3, 3, c, w, s);
            ds.DrawText(text, Area(x + 24, y - 3, tw + 8, 20), pal.Text2, Fmt(size));
            x += tw + 34;
        }
        if (filter.Length > 0) ds.DrawText(filter, Area(x, y - 3, 260, 20), pal.Text3, Fmt(size));
        return true;
    }
}
