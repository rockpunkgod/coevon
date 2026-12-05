using System.Diagnostics;
using System.Numerics;
using Microsoft.UI.Composition;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Hosting;
using Windows.Foundation;
using Windows.UI;

namespace ArchMap.Ui;

/// <summary>
/// A slow breathing ring around steps an agent is working on. It has its own visual, so the map itself is not redrawn. With
/// nothing running there is no visual and no timer, and when motion is reduced the ring stays still.
/// </summary>
public sealed partial class Halo : Grid
{
    sealed record Ring(ShapeVisual Visual, CompositionRoundedRectangleGeometry Shape, CompositionSpriteShape Line);

    const float Grow = 5, Stroke = 2.5f;
    const double BreathSeconds = 2.6;
    readonly Dictionary<string, Ring> rings = [];
    // About thirty steps a second look smooth over a breath this slow. The compositor animation used before changed the
    // picture about 200 times a second on the test PC and kept about 11% of a processor core busy while a task ran.
    readonly DispatcherTimer breathing = new() { Interval = TimeSpan.FromMilliseconds(33) };
    readonly Stopwatch clock = Stopwatch.StartNew();
    ContainerVisual? root;
    bool paused;

    public Halo()
    {
        IsHitTestVisible = false;
        SizeChanged += (_, _) => FitRoot();
        breathing.Tick += (_, _) => App.Guard(Breathe);
    }

    /// <summary>Nothing runs while another page covers the map.</summary>
    public void Pause(bool on)
    {
        paused = on;
        FollowMotion();
    }

    void FollowMotion()
    {
        var on = rings.Count > 0 && !paused && Motion.Enabled;
        if (!on) breathing.Stop();
        else if (!breathing.IsEnabled) breathing.Start();
        // A still ring keeps one brightness. A paused one keeps its last until the map is shown again.
        if (!Motion.Enabled && root != null) root.Opacity = 0.9f;
    }

    /// <summary>All rings share one brightness, between 0.25 and 0.95.</summary>
    void Breathe()
    {
        if (!Motion.Enabled) { FollowMotion(); return; }
        if (root == null || XamlRoot is { IsHostVisible: false }) return;
        root.Opacity = (float)(0.6 - 0.35 * Math.Cos(clock.Elapsed.TotalSeconds / BreathSeconds * Math.Tau));
    }

    void FitRoot()
    {
        if (root == null) return;
        root.Size = new Vector2((float)ActualWidth, (float)ActualHeight);
        root.Clip ??= root.Compositor.CreateInsetClip();
    }

    public void Show(IEnumerable<(string Id, Rect At)> steps, Color color)
    {
        var keep = new HashSet<string>();
        foreach (var (id, at) in steps)
        {
            keep.Add(id);
            if (root == null)
            {
                root = ElementCompositionPreview.GetElementVisual(this).Compositor.CreateContainerVisual();
                ElementCompositionPreview.SetElementChildVisual(this, root);
                FitRoot();
            }
            if (!rings.TryGetValue(id, out var ring))
            {
                rings[id] = ring = Create(root.Compositor, color);
                root.Children.InsertAtTop(ring.Visual);
            }
            var size = new Vector2((float)at.Width + Grow * 2, (float)at.Height + Grow * 2);
            ring.Visual.Offset = new Vector3((float)at.X - Grow, (float)at.Y - Grow, 0);
            ring.Visual.Size = size;
            ring.Shape.Offset = new Vector2(Stroke / 2);
            ring.Shape.Size = Vector2.Max(size - new Vector2(Stroke), Vector2.One);
            if (ring.Line.StrokeBrush is CompositionColorBrush brush && brush.Color != color) brush.Color = color;
        }
        foreach (var id in rings.Keys.Where(id => !keep.Contains(id)).ToList())
        {
            root?.Children.Remove(rings[id].Visual);
            rings[id].Visual.Dispose();
            rings.Remove(id);
        }
        FollowMotion();
    }

    static Ring Create(Compositor c, Color color)
    {
        var shape = c.CreateRoundedRectangleGeometry();
        shape.CornerRadius = new Vector2(9);
        var line = c.CreateSpriteShape(shape);
        line.StrokeBrush = c.CreateColorBrush(color);
        line.StrokeThickness = Stroke;
        var visual = c.CreateShapeVisual();
        visual.Shapes.Add(line);
        return new Ring(visual, shape, line);
    }
}
