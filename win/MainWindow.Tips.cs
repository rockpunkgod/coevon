using ArchMap.Ui;
using System.Text.Json;
using ArchMap.Model;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Dispatching;
using Windows.Foundation;

namespace ArchMap;

/// <summary>
/// Teaching by use: a tip points at the thing it explains the first time it matters, one tip at a time, and never again once
/// seen. There is no separate tutorial. Window tests turn tips off with ARCHMAP_TIPS=0 so nothing floats over what they press.
/// </summary>
public sealed partial class MainWindow
{
    TeachingTip? tip;
    HashSet<string>? tipsSeen;
    // What the open tip is about and the target being watched (while waiting or open).
    string? tipKey;
    FrameworkElement? tipTarget;
    sealed record TipRequest(string Key, FrameworkElement Target, string Title, string Text);
    TipRequest? pendingTip;
    DispatcherQueueTimer? tipWait;
    readonly List<ScrollViewer> tipScrolls = [];
    bool tipClosing, tipCheckQueued;
    // A tip that waits for the one before it to finish closing, so one TeachingTip is never closed and opened in the same frame.
    Action? afterClose;

    static string TipsFile => Path.Combine(Engine.LocalBase, "tips.json");
    static bool TipsOff => Environment.GetEnvironmentVariable("ARCHMAP_TIPS") == "0";

    HashSet<string> TipsSeen
    {
        get
        {
            if (tipsSeen != null) return tipsSeen;
            try { tipsSeen = JsonSerializer.Deserialize<HashSet<string>>(File.ReadAllText(TipsFile)) ?? []; }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException or JsonException) { tipsSeen = []; }
            return tipsSeen;
        }
    }

    public void Tip(string key, FrameworkElement target, string title, string text)
    {
        if (TipsOff || TipsSeen.Contains(key) || tip?.IsOpen == true || !InTipTree(target)) return;
        // Repeated requests for the same card must not extend its ten-second wait.
        if (pendingTip is not { } pending || pending.Key != key || pending.Target != target)
        {
            Release();
            pendingTip = new(key, target, title, text);
            tipTarget = target;
            target.Unloaded += TargetGone;
            target.EffectiveViewportChanged += TargetViewportChanged;
            target.LayoutUpdated += TargetLayoutUpdated;
            for (DependencyObject? at = target; at != null && at != Root; at = VisualTreeHelper.GetParent(at))
                if (at is ScrollViewer scroll)
                {
                    tipScrolls.Add(scroll);
                    scroll.ViewChanged += TargetScrolled;
                }
            tipWait = DispatcherQueue.CreateTimer();
            tipWait.Interval = TimeSpan.FromSeconds(10);
            tipWait.IsRepeating = false;
            tipWait.Tick += TipWaitExpired;
            tipWait.Start();
        }
        CheckTipTarget();
    }

    void CheckTipTarget()
    {
        if (tipTarget is not { } target) return;
        if (pendingTip is { } request)
        {
            if (!InTipTree(target)) Release();
            else if (!tipClosing && Shown(target)) OpenTip(request);
        }
        else if (tip is { IsOpen: true } && !Shown(target)) CloseTip();
    }

    void OpenTip(TipRequest request)
    {
        pendingTip = null;
        StopTipWait();
        if (tip == null)
        {
            // Closed by its own button, not by a click elsewhere: the tips ask for a click, and light dismiss would swallow it.
            tip = new TeachingTip { IsLightDismissEnabled = false, PreferredPlacement = TeachingTipPlacementMode.Auto,
                ShouldConstrainToRootBounds = true };
            tip.Closing += (_, _) =>
            {
                tipClosing = true;
                if (tipKey != null) Release();
            };
            // Never reuse the tip until the close animation has finished AND the next dispatcher turn has arrived.
            tip.Closed += (_, _) =>
            {
                tipClosing = true;
                if (tipKey != null) Release();
                tip.Target = null;
                DispatcherQueue.TryEnqueue(DispatcherQueuePriority.Low, () => App.Guard(() =>
                {
                    tipClosing = false;
                    var next = afterClose;
                    afterClose = null;
                    next?.Invoke();
                    CheckTipTarget();
                }));
            };
            Root.Children.Add(tip);
        }
        afterClose = null;
        tipKey = request.Key;
        tip.Target = request.Target;
        tip.Title = request.Title;
        tip.Subtitle = request.Text;
        tip.IsOpen = true;
        if (!tip.IsOpen || tipKey != request.Key) return;
        TipsSeen.Add(request.Key);
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(TipsFile)!);
            File.WriteAllText(TipsFile, JsonSerializer.Serialize(TipsSeen));
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
    }

    // Detached targets cannot be watched, even when a previously queued Loaded callback arrives late.
    bool InTipTree(FrameworkElement target)
    {
        if (target.XamlRoot == null) return false;
        for (DependencyObject? at = target; at != null; at = VisualTreeHelper.GetParent(at))
        {
            if (ReferenceEquals(at, Root)) return true;
        }
        return false;
    }

    /// <summary>At least half the target must survive the intersection of the window and every enclosing scroll viewport.</summary>
    bool Shown(FrameworkElement target)
    {
        if (!InTipTree(target) || target.ActualWidth <= 0 || target.ActualHeight <= 0) return false;
        // Hidden pages can retain visible and sized children; walk the whole path to the window.
        for (DependencyObject? at = target; at != null; at = VisualTreeHelper.GetParent(at))
        {
            if (at is UIElement { Visibility: not Visibility.Visible }) return false;
            if (ReferenceEquals(at, Root)) break;
        }
        Rect Bounds(FrameworkElement e, double width, double height) =>
            e.TransformToVisual(Root).TransformBounds(new Rect(0, 0, width, height));
        var bounds = Bounds(target, target.ActualWidth, target.ActualHeight);
        if (bounds.Width <= 0 || bounds.Height <= 0) return false;
        double left = bounds.Left, top = bounds.Top, right = bounds.Right, bottom = bounds.Bottom;
        bool ClipTo(Rect clip)
        {
            left = Math.Max(left, clip.Left);
            top = Math.Max(top, clip.Top);
            right = Math.Min(right, clip.Right);
            bottom = Math.Min(bottom, clip.Bottom);
            return right > left && bottom > top && (right - left) * (bottom - top) >= bounds.Width * bounds.Height / 2;
        }
        if (Root.XamlRoot is not { } xr ||
            !ClipTo(new Rect(0, 0, Math.Min(Root.ActualWidth, xr.Size.Width), Math.Min(Root.ActualHeight, xr.Size.Height)))) return false;
        // The presenter supplies the actual clipping rectangle (including the offset from the viewer's padding/scrollbars).
        // If a viewer has no presenter on this path, use its viewport dimensions instead.
        bool hasPresenter = false;
        for (DependencyObject? at = VisualTreeHelper.GetParent(target); at != null && at != Root; at = VisualTreeHelper.GetParent(at))
        {
            if (at is ScrollContentPresenter presenter)
            {
                if (!ClipTo(Bounds(presenter, presenter.ActualWidth, presenter.ActualHeight))) return false;
                hasPresenter = true;
            }
            if (at is ScrollViewer scroll)
            {
                if (!hasPresenter && !ClipTo(Bounds(scroll, scroll.ViewportWidth, scroll.ViewportHeight))) return false;
                hasPresenter = false;
            }
        }
        return true;
    }

    void TargetViewportChanged(FrameworkElement sender, EffectiveViewportChangedEventArgs e) => QueueTipCheck();
    void TargetLayoutUpdated(object? sender, object e) => QueueTipCheck();
    void TargetScrolled(object? sender, ScrollViewerViewChangedEventArgs e) => QueueTipCheck();

    void QueueTipCheck()
    {
        // Layout and scrolling can notify several times per frame. Check once, after layout has settled.
        if (tipCheckQueued) return;
        tipCheckQueued = DispatcherQueue.TryEnqueue(DispatcherQueuePriority.Low, () => App.Guard(() =>
        {
            tipCheckQueued = false;
            CheckTipTarget();
        }));
    }

    void TipWaitExpired(DispatcherQueueTimer sender, object args)
    {
        if (sender == tipWait && pendingTip != null) Release();
    }

    void StopTipWait()
    {
        if (tipWait == null) return;
        tipWait.Stop();
        tipWait.Tick -= TipWaitExpired;
        tipWait = null;
    }

    void TargetGone(object sender, RoutedEventArgs e)
    {
        if (ReferenceEquals(sender, tipTarget)) CloseTip();
    }

    void Release()
    {
        StopTipWait();
        pendingTip = null;
        if (tipTarget != null)
        {
            tipTarget.Unloaded -= TargetGone;
            tipTarget.EffectiveViewportChanged -= TargetViewportChanged;
            tipTarget.LayoutUpdated -= TargetLayoutUpdated;
        }
        foreach (var scroll in tipScrolls) scroll.ViewChanged -= TargetScrolled;
        tipScrolls.Clear();
        tipTarget = null;
        tipKey = null;
    }

    /// <summary>The first map with steps: what clicking one does.</summary>
    void TipForMap()
    {
        if (TipsOff || view != "graph" || Data is not { Nodes.Count: > 0 }) return;
        // Points at the page title, so it does not cover the map it talks about.
        DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
        {
            if (view == "graph" && EmptyHost.Visibility != Visibility.Visible && Data is { Nodes.Count: > 0 })
                Tip("map", PageTitle, Tr.T("tips-click-step-try"), Tr.T("tips-right-pane-says-what"));
        }));
    }

    /// <param name="then">What follows once the tip has gone. It is set before the tip closes, because without animations
    /// closing can finish at once; with nothing open it runs straight away. Closed from outside (another page), nothing
    /// follows.</param>
    void CloseTip(Action? then = null)
    {
        if (TipsOff) return;
        Release();
        afterClose = then;
        if (tip is { IsOpen: true })
        {
            tipClosing = true;
            tip.IsOpen = false;
        }
        else if (!tipClosing && then != null)
        {
            afterClose = null;
            then();
        }
    }

    /// <summary>The first selection: what can be done with it. The tip goes with the bar it points at.</summary>
    void TipForSelection()
    {
        if (TipsOff) return;
        if (selection.Visibility != Visibility.Visible)
        {
            if (tipTarget == selection) CloseTip();
            return;
        }
        DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
        {
            if (selection.Visibility != Visibility.Visible) return;
            // Picking a step is what the map tip asked for, so it has done its work; the selection's tip follows once it has gone.
            if (tipKey == "map" && tip is { IsOpen: true })
            {
                CloseTip(then: TipForSelection);
                return;
            }
            // Still closing: the selection's tip is already waiting for it.
            if (afterClose != null) return;
            Tip("selection", selection, Tr.T("tips-once-selected"), Tr.T("tips-you-can-ask-what"));
        }));
    }
}
