using ArchMap.Ui;
using System.Text.Json;
using ArchMap.Model;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;

namespace ArchMap;

/// <summary>
/// Teaching by use: a tip points at the thing it explains the first time it matters, one tip at a time, and never again once
/// seen. There is no separate tutorial. Window tests turn tips off with ARCHMAP_TIPS=0 so nothing floats over what they press.
/// </summary>
public sealed partial class MainWindow
{
    TeachingTip? tip;
    HashSet<string>? tipsSeen;
    // What the open tip is about and what it points at, so it goes when that does.
    string? tipKey;
    FrameworkElement? tipTarget;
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
        if (TipsOff || TipsSeen.Contains(key) || tip?.IsOpen == true || !Shown(target)) return;
        if (tip == null)
        {
            // Closed by its own button, not by a click elsewhere: the tips ask for a click, and light dismiss would swallow it.
            tip = new TeachingTip { IsLightDismissEnabled = false, PreferredPlacement = TeachingTipPlacementMode.Auto };
            // Closing ends after its animation; by then another tip may have opened, and that one keeps its target.
            tip.Closed += (_, _) =>
            {
                if (tip is not { IsOpen: false }) return;
                tip.Target = null;
                Release();
                if (afterClose is { } next)
                {
                    afterClose = null;
                    DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(next));
                }
            };
            Root.Children.Add(tip);
        }
        Release();
        // A tip that opens is the one that was waited for, or replaces it.
        afterClose = null;
        tipKey = key;
        tipTarget = target;
        // A card rebuilt or a page taken away takes its tip with it.
        target.Unloaded += TargetGone;
        tip.Target = target;
        tip.Title = title;
        tip.Subtitle = text;
        tip.IsOpen = true;
        TipsSeen.Add(key);
        try
        {
            Directory.CreateDirectory(Path.GetDirectoryName(TipsFile)!);
            File.WriteAllText(TipsFile, JsonSerializer.Serialize(TipsSeen));
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
    }

    /// <summary>
    /// On screen right now: in this window's tree, laid out, and with nothing above it hidden. A page that is not shown keeps its
    /// children visible and sized, so every level up to the window is looked at.
    /// </summary>
    bool Shown(FrameworkElement target)
    {
        if (target.XamlRoot == null || target.ActualWidth <= 0) return false;
        for (DependencyObject? at = target; at != null; at = VisualTreeHelper.GetParent(at))
        {
            if (at is UIElement { Visibility: not Visibility.Visible }) return false;
            if (ReferenceEquals(at, Root)) return true;
        }
        return false;
    }

    void TargetGone(object sender, RoutedEventArgs e)
    {
        if (ReferenceEquals(sender, tipTarget)) CloseTip();
    }

    void Release()
    {
        if (tipTarget != null) tipTarget.Unloaded -= TargetGone;
        tipTarget = null;
        tipKey = null;
    }

    /// <summary>The first map with steps: what clicking one does.</summary>
    void TipForMap()
    {
        if (view != "graph" || Data is not { Nodes.Count: > 0 }) return;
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
        afterClose = then;
        if (tip is { IsOpen: true }) tip.IsOpen = false;
        else if (then != null)
        {
            afterClose = null;
            then();
        }
    }

    /// <summary>The first selection: what can be done with it. The tip goes with the bar it points at.</summary>
    void TipForSelection()
    {
        if (selection.Visibility != Visibility.Visible)
        {
            if (tip is { IsOpen: true } && tip.Target == selection) CloseTip();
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
