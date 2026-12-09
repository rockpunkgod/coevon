using ArchMap.Ui;
using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using Windows.Foundation;

namespace ArchMap.Views;

public sealed partial class TeamPage
{
    Canvas canvas = new() { FlowDirection = FlowDirection.LeftToRight };
    readonly Dictionary<int, TextBlock> cardErrors = new();
    int canvasGeneration;

    Brush CanvasSelection(ElementTheme theme) => Res.HighContrast
        ? Res.Brush("TeamSelectionBrush", theme)
        : new SolidColorBrush(Palette.For(theme).Accent);

    /// <summary>Each direction has its own side of the cards, with a separate port for every incident edge.
    /// The layout is left-to-right in every language; only the card and label contents follow the language.</summary>
    void Draw()
    {
        var surface = canvas;
        var generation = ++canvasGeneration;
        canvas.Children.Clear();
        cardErrors.Clear();
        const double width = 210, stride = 248, margin = 12;
        int Index(string id) => Members.ToList().FindIndex(m => V(m, "id") == id);
        var routes = Edges.Select((n, i) => (Index: i, From: Index(V(n, "from")), To: Index(V(n, "to"))))
            .Where(r => r.From >= 0 && r.To >= 0).ToList();
        var forward = routes.Where(r => r.From <= r.To).ToList();
        var backward = routes.Where(r => r.From > r.To).ToList();
        double ArcHeight(int lane) => 68 + lane * 48;
        var top = margin + (forward.Count > 0 ? ArcHeight(forward.Count - 1) : 0);
        var cards = new List<Border>();
        var edges = new List<UIElement>();
        bool queued = false;
        canvas.Width = Math.Max(300, Members.Count * stride - (stride - width) + margin * 2);

        // Lay out the real controls first. DesiredSize before adding the card cannot account for
        // the button template, inherited font or an entry pill, and is not its rendered height.
        canvas.Height = top + margin + Math.Max(160, 68 + backward.Count * 48);
        void QueueRoutes()
        {
            if (queued || generation != canvasGeneration || surface != canvas) return;
            queued = true;
            DispatcherQueue.TryEnqueue(DispatcherQueuePriority.Low, () =>
            {
                queued = false;
                if (generation != canvasGeneration || surface != canvas || draft == null || tabs.SelectedItem != configTab) return;
                if (cards.Any(card => card.ActualHeight <= 0 || card.ActualWidth <= 0)) return;
                DrawRoutes();
            });
        }

        for (var i = 0; i < Members.Count; i++)
        {
            var m = Members[i];
            var index = i;
            var error = Kit.Tone("danger", MemberIssue(i));
            error.MaxLines = 2;
            error.Visibility = error.Text.Length == 0 ? Visibility.Collapsed : Visibility.Visible;
            cardErrors[i] = error;
            var title = Kit.Strong(DisplayName(m));
            title.MaxLines = 1;
            title.TextTrimming = TextTrimming.CharacterEllipsis;
            var duty = Kit.Hint(Role(m));
            duty.MaxLines = 2;
            duty.TextTrimming = TextTrimming.CharacterEllipsis;
            duty.Visibility = DisplayName(m) == Role(m) ? Visibility.Collapsed : Visibility.Visible;
            var body = Kit.Column(4, title, duty, Kit.Hint(Provider(V(m, "client")) + " · " + ModelName(m)),
                Kit.Hint(T(V(m, "permission"))),
                V(m, "id") == V(draft, "entry") ? Kit.Pill("accent", T("entry")) : null, error);
            var button = new Button
            {
                Content = body, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch,
                VerticalContentAlignment = VerticalAlignment.Top, FlowDirection = Tr.Direction,
                BorderThickness = new Thickness(0), Padding = new Thickness(12),
            };
            AutomationProperties.SetName(button, DisplayName(m));
            button.Click += (_, _) => SelectCanvas(index, -1);
            var card = new Border
            {
                Width = width, Child = button, CornerRadius = new CornerRadius(6),
                BorderThickness = new Thickness(2),
                BorderBrush = i == member ? CanvasSelection(ActualTheme) : Res.Brush("CardStrokeColorDefaultBrush", ActualTheme),
            };
            Canvas.SetLeft(card, i * stride + margin);
            Canvas.SetTop(card, top);
            Canvas.SetZIndex(card, 1);
            cards.Add(card);
            card.SizeChanged += (_, _) => QueueRoutes();
            card.Loaded += (_, _) => QueueRoutes();
            canvas.Children.Add(card);
        }

        // A resize or a new validation message changes only the routes, not the cards or their focus.
        void DrawRoutes()
        {
            foreach (var item in edges) surface.Children.Remove(item);
            edges.Clear();
            var theme = surface.ActualTheme;
            foreach (var (card, index) in cards.Select((card, index) => (card, index)))
            {
                card.Background = Res.Brush("TeamMemberBackgroundBrush", theme);
                card.BorderBrush = index == member ? CanvasSelection(theme) : Res.Brush("CardStrokeColorDefaultBrush", theme);
            }
            var bottom = cards.Select(c => Canvas.GetTop(c) + c.ActualHeight).DefaultIfEmpty(top).Max();
            surface.Height = bottom + margin + (backward.Count > 0 ? ArcHeight(backward.Count - 1) : 0);
            Side(forward, true, bottom, theme);
            Side(backward, false, bottom, theme);
        }

        void AddRoute(UIElement item, int layer)
        {
            Canvas.SetZIndex(item, layer);
            edges.Add(item);
            surface.Children.Add(item);
        }

        void Side(List<(int Index, int From, int To)> rows, bool above, double bottom, ElementTheme theme)
        {
            // Allocate ports in edge order on the same edge of each card. A self-edge has two distinct ports.
            var ports = new Dictionary<(int Edge, bool End), double>();
            for (var i = 0; i < Members.Count; i++)
            {
                var incident = rows.SelectMany(r => new[] { (r.Index, End: false, Card: r.From), (r.Index, End: true, Card: r.To) })
                    .Where(p => p.Card == i).ToList();
                for (var j = 0; j < incident.Count; j++)
                    ports[(incident[j].Index, incident[j].End)] =
                        Canvas.GetLeft(cards[i]) + cards[i].ActualWidth * (j + 1) / (incident.Count + 1);
            }
            for (var lane = 0; lane < rows.Count; lane++)
            {
                var route = rows[lane];
                var index = route.Index;
                var x = ports[(index, false)];
                var y = ports[(index, true)];
                var selected = index == edge;
                var thickness = selected ? 3d : 2d;
                double EdgeY(Border card) => Canvas.GetTop(card) + (above ? 0 : card.ActualHeight);
                var start = new Point(x, EdgeY(cards[route.From]));
                // Leave half the stroke outside the destination so its tip touches, not covers, the border.
                var end = new Point(y, EdgeY(cards[route.To]) + (above ? -thickness / 2 : thickness / 2));
                var curveY = above ? top - ArcHeight(lane) : bottom + ArcHeight(lane);
                var a = new Point(x, curveY);
                var b = new Point(y, curveY);
                var figure = new PathFigure { StartPoint = start };
                figure.Segments.Add(new BezierSegment { Point1 = a, Point2 = b, Point3 = end });
                var geometry = new PathGeometry();
                geometry.Figures.Add(figure);
                var stroke = selected ? CanvasSelection(theme) : Res.Brush("TeamRelationBrush", theme);
                var kind = V(Edges[index], "kind");
                var line = new Microsoft.UI.Xaml.Shapes.Path
                {
                    Data = geometry, Stroke = stroke, StrokeThickness = thickness,
                    StrokeDashArray = kind switch
                    {
                        "assign" => new DoubleCollection(),
                        "handoff" => new DoubleCollection { 8, 4 },
                        "review" => new DoubleCollection { 2, 4 },
                        _ => new DoubleCollection { 8, 3, 2, 3 },
                    },
                };
                line.PointerPressed += (_, _) => SelectCanvas(-1, index);
                AddRoute(line, 0);
                // The tangent at the destination is vertical. There is exactly one arrowhead, on that end.
                var tailY = end.Y + (above ? -9 : 9);
                var arrow = new Polyline
                {
                    Stroke = stroke, StrokeThickness = thickness,
                    Points = new PointCollection { new(end.X - 5, tailY), end, new(end.X + 5, tailY) },
                };
                AddRoute(arrow, 0);
                var label = Btn(kind, () => SelectCanvas(-1, index));
                label.FlowDirection = Tr.Direction;
                if (selected)
                {
                    label.BorderBrush = stroke;
                    label.BorderThickness = new Thickness(2);
                }
                // A native button's background is translucent. An opaque backing above all the
                // curves also masks crossing routes, including those added after this label.
                var backing = new Border
                {
                    Child = label, CornerRadius = new CornerRadius(4),
                    Background = Res.Brush("TeamLabelBackgroundBrush", theme),
                };
                var mid = new Point((start.X + 3 * a.X + 3 * b.X + end.X) / 8,
                    (start.Y + 3 * a.Y + 3 * b.Y + end.Y) / 8);
                backing.SizeChanged += (_, size) =>
                {
                    Canvas.SetLeft(backing, Math.Clamp(mid.X - size.NewSize.Width / 2, 0,
                        Math.Max(0, surface.Width - size.NewSize.Width)));
                    Canvas.SetTop(backing, mid.Y - size.NewSize.Height / 2);
                };
                Canvas.SetLeft(backing, mid.X);
                Canvas.SetTop(backing, mid.Y);
                AddRoute(backing, 2);
            }
        }

        QueueRoutes();
    }

    void SelectCanvas(int selectedMember, int selectedEdge)
    {
        member = selectedMember;
        edge = selectedEdge;
        Draw();
        Edit();
        ShowIssues();
    }
}
