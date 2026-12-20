using System.Numerics;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.Graphics.Canvas;
using Windows.Foundation;

namespace ArchMap.Views;

public sealed partial class GraphView
{
    bool selecting;
    Point selectionEnd;

    Rect SelectionBounds(Point end) => Area(Math.Min(downAt.X, end.X), Math.Min(downAt.Y, end.Y),
        Math.Max(1, Math.Abs(downAt.X - end.X)), Math.Max(1, Math.Abs(downAt.Y - end.Y)));

    void SelectBox(Point end, bool add)
    {
        if (L == null || RunOverlay.Preview != null) return;
        var box = SelectionBounds(end);
        bool Hits(Rect rect)
        {
            var r = S(rect);
            return r.Right > box.Left && r.Left < box.Right && r.Top < box.Bottom && r.Bottom > box.Top;
        }
        var items = L.Rows.Where(x => Hits(x.Value.R)).Select(x => x.Key)
            .Concat(L.Mods.Where(x => Hits(x.Value.R)).Select(x => x.Key)).ToArray();
        host.Select(add ? host.Sel.Concat(items) : items, items.FirstOrDefault());
    }

    string BoundaryTip(string id)
    {
        if (data?.Signals is not { } layer || !layer.Steps.TryGetValue(id, out var nodes)) return "";
        foreach (var n in nodes)
            if (layer.Checks.GetValueOrDefault(n.Id)?.FirstOrDefault(t => t.Failed) is { } test)
                return $"\n\n{n.Name} · {test.BasisText}\n{test.Details}";
        return "";
    }

    void DrawSignals(CanvasDrawingSession ds, SignalOverlay layer)
    {
        if (L == null) return;
        var red = Palette.C(225, 65, 76);
        var yellow = Palette.C(230, 163, 30);
        var violet = Palette.C(168, 104, 223);
        var boxes = new Dictionary<string, Rect>();
        foreach (var id in layer.Steps.Keys)
        {
            if (L.Rows.TryGetValue(id, out var row)) boxes[id] = S(row.R);
            else if (L.Mods.TryGetValue(id, out var mod)) boxes[id] = S(mod.R);
        }

        // Keep frame order visible even on a dense map. Other connections follow focus.
        var seen = new HashSet<(string, string)>();
        foreach (var (from, to, kind) in layer.Links)
        {
            if (!boxes.TryGetValue(from, out var a) || !boxes.TryGetValue(to, out var b)) continue;
            if (kind != "frame" && layer.Links.Count > 40 && !host.SelSet.Contains(from) && !host.SelSet.Contains(to)
                && hoverId != from && hoverId != to) continue;
            if (!seen.Add((from, to))) continue;
            var color = kind == "frame" ? red : kind == "state" ? violet : pal.AccentText;
            var y1 = (float)(a.Y + a.Height / 2);
            var y2 = (float)(b.Y + b.Height / 2);
            bool left = b.Right < a.Left;
            var x1 = (float)(left ? a.Left : a.Right);
            var x2 = (float)(a.Right < b.Left ? b.Left : b.Right);
            var lane = a.Right < b.Left || left ? (x1 + x2) / 2 : Math.Max(x1, x2) + 14;
            List<Vector2> points = [new(x1, y1), new(lane, y1), new(lane, y2), new(x2, y2)];
            DrawPath(ds, points, color, kind == "frame" ? 2.5f : 1.7f, kind is not ("frame" or "call"), 5);
            if (kind is not ("env" or "frame")) Arrow(ds, points[^2], points[^1], color, 5);
        }
        foreach (var (id, r) in boxes)
        {
            if (r.Bottom < 0 || r.Top > ActualHeight || r.Right < 0 || r.Left > ActualWidth) continue;
            var nodes = layer.Steps[id];
            bool stack = nodes.Any(n => n.Frames.Length != 0);
            bool missing = nodes.Any(n => n.Missing);
            bool risk = nodes.Any(n => n.Events.Any(e => e.Risk));
            bool hot = nodes.Any(n => n.Hot);
            var failed = nodes.Select(n => layer.Checks.GetValueOrDefault(n.Id)?.FirstOrDefault(t => t.Failed))
                .FirstOrDefault(t => t != null);
            var pending = nodes.Any(n => layer.Skipped.Contains(n.Id) ||
                layer.Checks.GetValueOrDefault(n.Id)?.Any(t => t.Status is "review" or "blocked") == true);
            var color = stack || failed != null ? red : missing || pending ? yellow : risk ? violet : pal.AccentText;
            ds.DrawRoundedRectangle(r, 5, 5, color, stack || failed != null ? 2.8f : 1.8f);
            var x = (float)r.Left + 4;
            var y = (float)r.Top + 5;
            if (hot) ds.FillCircle(x, y, 4.5f, pal.Ok);
            if (missing) ds.FillCircle(x + 11, y, 4.5f, yellow);
            if (risk) ds.FillCircle(x + 22, y, 4.5f, violet);
            if (zoom < 0.55) continue;
            var sample = nodes.Select(n => layer.Values.GetValueOrDefault(n.Id)?.FirstOrDefault()).FirstOrDefault(s => s != null);
            var frame = nodes.SelectMany(n => n.Frames).DefaultIfEmpty().Min();
            var badge = (frame > 0 ? $"#{frame}" : "") + (sample == null ? "" : (frame > 0 ? "  " : "") + sample.Badge);
            if (failed != null) badge = failed.Badge;
            else if (pending) badge = "?";
            else if (nodes.Any(n => layer.Checks.ContainsKey(n.Id))) badge = "✓";
            if (badge.Length == 0) continue;
            var max = (float)Math.Clamp(r.Width * .6, 40, 260);
            Pill(ds, badge, new((float)r.Right - Math.Min(max, TextWidth(ds, badge, 11)) / 2 - 9, (float)(r.Top + r.Height / 2)),
                pal.Text1, pal.CardRaised, color, 11, maxW: max);
        }
    }
}
