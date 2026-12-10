using System.Text.Json;
using ArchMap.Views;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;

namespace ArchMap.Ui;

/// <summary>Opt-in visual-tree diagnostics for window tests. Never touches live text or automation properties.</summary>
internal sealed class LayoutProbe
{
    readonly FrameworkElement root;
    readonly string path;
    readonly TextBlock measure = new() { TextWrapping = TextWrapping.NoWrap, TextTrimming = TextTrimming.None };
    string? last;
    long seq;

    LayoutProbe(FrameworkElement root, string directory)
    {
        this.root = root;
        path = Path.Combine(directory, "layout.json");
    }

    public static void Start(FrameworkElement root, string? directory)
    {
        // No probe instance, measuring element, timer, or filesystem work in ordinary windows.
        if (string.IsNullOrEmpty(directory) || !Path.IsPathFullyQualified(directory)) return;
        try
        {
            Directory.CreateDirectory(directory);
            var probe = new LayoutProbe(root, directory);
            var timer = root.DispatcherQueue.CreateTimer();
            timer.Interval = TimeSpan.FromMilliseconds(700);
            timer.IsRepeating = true;
            timer.Tick += (_, _) => probe.Tick();
            root.Unloaded += (_, _) => timer.Stop();
            timer.Start();
        }
        catch { /* A test diagnostic must never prevent a window from opening. */ }
    }

    sealed record WindowSize(double w, double h, double scale);
    sealed record TextEntry(string text, bool trimmed, string wrap, string trimming, int maxLines,
        double x, double y, double w, double h, double? natural, bool tooltip, string owner, bool popup);
    sealed record CanvasEntry(string name, bool ltr);

    void Tick()
    {
        try
        {
            if (root.XamlRoot is not { } xr) return;
            var scale = xr.RasterizationScale;
            var window = new WindowSize(xr.Size.Width * scale, xr.Size.Height * scale, scale);
            var texts = new List<TextEntry>();
            var canvases = new List<CanvasEntry>();
            var seen = new HashSet<DependencyObject>();

            // Popup children may also be reachable from Root. Mark those subtrees as popups
            // even when reached during the root walk, and visit each visual only once.
            var popupRoots = VisualTreeHelper.GetOpenPopupsForXamlRoot(xr)
                .Where(p => p.IsOpen && p.Visibility == Visibility.Visible && p.Opacity > 0)
                .Select(p => p.Child).OfType<DependencyObject>().ToHashSet();
            Walk(root, false);
            foreach (var child in popupRoots) Walk(child, true);

            var content = JsonSerializer.Serialize(new { window, texts, canvases });
            if (content == last) return;
            var next = seq + 1;
            var json = JsonSerializer.Serialize(new { seq = next, at = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds(), window, texts, canvases });
            File.WriteAllText(path + ".tmp", json);
            File.Move(path + ".tmp", path, overwrite: true);
            seq = next;
            last = content;

            void Walk(DependencyObject node, bool popup)
            {
                if (!seen.Add(node)) return;
                popup |= popupRoots.Contains(node);
                if (node is UIElement ui && (ui.Visibility != Visibility.Visible || ui.Opacity <= 0)) return;
                if (node is FrameworkElement e)
                {
                    if (e.ActualWidth <= 0 || e.ActualHeight <= 0) return;
                    if (e is TextBlock t)
                        Record(t, t.Text, t.IsTextTrimmed, t.TextWrapping, t.TextTrimming, t.MaxLines,
                            t.FontFamily, t.FontSize, t.FontWeight, t.FontStyle, t.FontStretch, t.CharacterSpacing, popup);
                    else if (e is RichTextBlock r)
                        Record(r, string.Join("\n", r.Blocks.OfType<Paragraph>().Select(p => InlineText(p.Inlines))),
                            r.IsTextTrimmed, r.TextWrapping, r.TextTrimming, r.MaxLines,
                            r.FontFamily, r.FontSize, r.FontWeight, r.FontStyle, r.FontStretch, r.CharacterSpacing, popup);

                    string? name = e switch
                    {
                        GraphView => "GraphView",
                        DrillView => "DrillView",
                        Canvas when Ancestors(e).OfType<TeamPage>().Any(team => team.IsLayoutCanvas(e)) => "TeamCanvas",
                        _ => null,
                    };
                    if (name != null)
                    {
                        var transform = e.TransformToVisual(null);
                        canvases.Add(new(name, transform.TransformPoint(new Point(0, 0)).X <
                            transform.TransformPoint(new Point(e.ActualWidth, 0)).X));
                    }
                }
                for (int i = 0; i < VisualTreeHelper.GetChildrenCount(node); i++)
                    Walk(VisualTreeHelper.GetChild(node, i), popup);
            }

            void Record(FrameworkElement e, string text, bool trimmed, TextWrapping wrap, TextTrimming trimming, int maxLines,
                FontFamily font, double size, Windows.UI.Text.FontWeight weight, Windows.UI.Text.FontStyle style,
                Windows.UI.Text.FontStretch stretch, int spacing, bool popup)
            {
                var bounds = e.TransformToVisual(null).TransformBounds(new Rect(0, 0, e.ActualWidth, e.ActualHeight));
                double? natural = null;
                if (wrap == TextWrapping.NoWrap && trimming == TextTrimming.None)
                {
                    measure.Text = text;
                    measure.FontFamily = font;
                    measure.FontSize = size;
                    measure.FontWeight = weight;
                    measure.FontStyle = style;
                    measure.FontStretch = stretch;
                    measure.CharacterSpacing = spacing;
                    measure.Language = e.Language;
                    measure.FlowDirection = e.FlowDirection;
                    measure.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
                    natural = measure.DesiredSize.Width * scale;
                }
                var chain = Ancestors(e);
                bool tooltip = chain.Take(4).Any(a => ToolTipService.GetToolTip(a) != null);
                string owner = chain.Select(a =>
                {
                    var name = AutomationProperties.GetName(a);
                    return string.IsNullOrEmpty(name) ? AutomationProperties.GetAutomationId(a) : name;
                }).FirstOrDefault(s => !string.IsNullOrEmpty(s)) ?? "";
                texts.Add(new(text, trimmed, wrap.ToString(), trimming.ToString(), maxLines, bounds.X * scale, bounds.Y * scale,
                    bounds.Width * scale, bounds.Height * scale, natural, tooltip, owner, popup));
            }
        }
        catch { /* A changing visual tree or locked file can be retried on the next tick. */ }
    }

    static IEnumerable<DependencyObject> Ancestors(DependencyObject node)
    {
        for (DependencyObject? a = node; a != null; a = VisualTreeHelper.GetParent(a))
            yield return a;
    }

    static string InlineText(InlineCollection inlines) => string.Concat(inlines.Select(i => i switch
    {
        Run run => run.Text,
        Span span => InlineText(span.Inlines),
        LineBreak => "\n",
        _ => "",
    }));
}
