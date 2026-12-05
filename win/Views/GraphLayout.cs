using ArchMap.Ui;
using ArchMap.Model;
using Windows.Foundation;

namespace ArchMap.Views;

public sealed class RowBox
{
    public required string Id;
    public required StageBox Stage;
    public Rect R;
    public int Index;
    public double Cy => R.Y + R.Height / 2;
}

public sealed class StageBox
{
    public required Stage S;
    public Rect R;
    public Rect Header;
    public int Col;
    public int Band;                     // 0 main path, 1 off the main path
    public int Slot;                     // lane colour
    public List<RowBox> Rows = new();
    public List<(string Text, Rect R)> Groups = new();
}

public sealed class ModBox
{
    public required Module M;
    public Rect R;
    public int Dock;
    public bool Device;
    public string Short = "";
    public bool Hub;
    public double Cx => R.X + R.Width / 2;
}

public sealed class Route
{
    public required string Kind;         // handoff, loop, link, exit, via, uses
    public required string Source;
    public required string Target;
    public string? Label;
    public string? How;
    public List<Point> Pts = new();
    public Point LabelAt;
    public bool LabelAbove;
    public bool ArrowEnd = true;
    public bool ArrowStart;
    public bool Dashed;
    public bool Far;                     // a via between docks: drawn only when one end is in focus
    public bool Gutter;                  // runs in the gap between two columns: its label must fit the gap
    public bool Beside;                  // an arc on a card's left edge: its label goes to the left of the arc, never over the card
    public double Room;                  // for a label beside its arc: the free width to the arc's left, in map units
}

public sealed class BandBox
{
    public required string Title;
    public string? Sub;
    public Point At;
}

/// <summary>
/// The clear map: main-path stages left to right as columns (steps on a rail inside each card), the stages off the main path
/// in a second row under them, and every interface module docked under the column whose steps use it most. Relations are
/// routed orthogonally through the gutters between columns, so no line ever crosses a card.
/// </summary>
public sealed class GraphLayout
{
    public const double CardW = 280, HeadH = 62, RowH = 34, GroupH = 26, PadB = 10, Gap = 132, Margin = 56;
    public const double ModW = 134, ModH = 48, ModGapX = 12, ModGapY = 12, BandTitleH = 34;

    public readonly List<StageBox> Stages = new();
    public readonly Dictionary<string, StageBox> StageById = new();
    public readonly Dictionary<string, RowBox> Rows = new();
    public readonly Dictionary<string, ModBox> Mods = new();
    public readonly List<Route> Flow = new();
    public readonly Dictionary<(string Step, string Mod), Route> Uses = new();
    public readonly List<BandBox> Bands = new();
    public readonly List<string> DockTitles = new();
    public readonly Dictionary<int, Rect> DockRects = new();
    public Rect Bounds;
    public int Cols;

    public double ColLeft(int c) => Margin + c * (CardW + Gap);

    public static GraphLayout Build(MapData d)
    {
        var g = new GraphLayout();
        g.Place(d);
        return g;
    }

    void Place(MapData d)
    {
        var main = d.Stages.Where(s => s.Main).ToList();
        var other = d.Stages.Where(s => !s.Main).ToList();
        if (main.Count == 0) { main = other; other = new(); }
        Cols = Math.Max(1, Math.Max(main.Count, other.Count));

        // loops and links that jump between stages; only those going back (or skipping ahead) use the channel above
        // the main row — a link to the next stage runs forward through the gutter, so it never looks like a loop
        var jumps = d.Doc.Loops.Select(l => (l, "loop")).Concat(d.Doc.Links.Select(l => (l, "link")))
            .Where(x => StageKey(d, x.l.From) != StageKey(d, x.l.To)).ToList();
        MainIndex = main.Select((s, i) => (s.Id, i)).ToDictionary(x => x.Id, x => x.i);
        var channel = jumps.Count(x => !NextStage(d, x.l));
        double y = Margin;
        Bands.Add(new BandBox { Title = Tr.T("layout-main-path"), At = new Point(Margin, y) });
        y += BandTitleH + (channel > 0 ? 22 + channel * 16 : 0);
        double mainTop = y, mainBottom = y;
        for (int c = 0; c < main.Count; c++)
            mainBottom = Math.Max(mainBottom, PlaceStage(d, main[c], c, 0, mainTop).R.Bottom);
        double bottom = mainBottom;
        // The stages off the main path are one row under one title, their tops on one line, so a stage in a short column is
        // not mistaken for a part of the main path above it.
        if (other.Count > 0)
        {
            var top = mainBottom + 64;
            Bands.Add(new BandBox { Title = Tr.T("layout-off-main-path"), At = new Point(ColLeft(0), top) });
            for (int c = 0; c < other.Count; c++)
                bottom = Math.Max(bottom, PlaceStage(d, other[c], c, 1, top + BandTitleH).R.Bottom);
        }
        double modBottom = bottom;
        if (d.Modules.Count > 0)
            modBottom = PlaceModules(d, bottom + 86);
        RouteFlow(d, jumps, mainTop);
        RouteUses(d);
        RouteVia(d, modBottom);
        var right = ColLeft(Cols - 1) + CardW;
        foreach (var m in Mods.Values) right = Math.Max(right, m.R.Right);
        Bounds = new Rect(0, 0, right + Margin, Math.Max(modBottom, bottom) + Margin + 30);
    }

    Dictionary<string, int> MainIndex = new();

    /// <summary>A link from a main-path stage into the very next one: it goes forward, not round.</summary>
    bool NextStage(MapData d, FlowRef l) =>
        MainIndex.TryGetValue(StageKey(d, l.From), out var a) && MainIndex.TryGetValue(StageKey(d, l.To), out var b) && b == a + 1;

    static string StageKey(MapData d, string id) =>
        d.StageById.ContainsKey(id) ? id : d.StageOf.TryGetValue(id, out var s) ? s.Id : id;

    StageBox PlaceStage(MapData d, Stage s, int col, int band, double top)
    {
        var box = new StageBox { S = s, Col = col, Band = band, Slot = d.Slot(s.Lane) };
        double x = ColLeft(col), y = top + HeadH;
        string? group = null;
        int i = 0;
        foreach (var n in s.Nodes)
        {
            if (!string.IsNullOrEmpty(n.Group) && n.Group != group)
            {
                box.Groups.Add((n.Group!, new Rect(x, y, CardW, GroupH)));
                y += GroupH;
            }
            group = n.Group;
            var row = new RowBox { Id = n.Id, Stage = box, R = new Rect(x, y, CardW, RowH), Index = i++ };
            box.Rows.Add(row);
            Rows[n.Id] = row;
            y += RowH;
        }
        box.R = new Rect(x, top, CardW, y - top + PadB);
        box.Header = new Rect(x, top, CardW, HeadH);
        Stages.Add(box);
        StageById[s.Id] = box;
        return box;
    }

    /// <summary>
    /// Short badge text: "遥控器接收机 DT7" → DT7, "DeepSeek API" → DeepSeek, "SQLite autopilot.db" → SQLite, "退款页面接口" →
    /// 退款页面. A Chinese name loses a closing word every module has ("接口", "模块", "服务"); one still too long is cut with an
    /// ellipsis, never silently, and the whole name is on the module's tooltip.
    /// </summary>
    public static string ShortName(Module m)
    {
        var name = m.Name;
        foreach (var open in new[] { '（', '(' })
        {
            var k = name.IndexOf(open);
            if (k > 0) name = name[..k];
        }
        var parts = name.Split(' ', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
        if (parts.Length == 0) return m.Id;
        bool Ascii(string p) => p.Any(char.IsLetterOrDigit) && p.All(ch => ch < 128);
        if (Ascii(parts[0])) return parts[0];
        var latin = parts.FirstOrDefault(p => Ascii(p) && p.Any(char.IsDigit)) ?? parts.FirstOrDefault(Ascii);
        if (latin != null && latin.Length >= 2) return latin;
        var word = parts[0];
        foreach (var tail in new[] { "接口", "模块", "服务" })
            if (word.Length > tail.Length + 1 && word.EndsWith(tail, StringComparison.Ordinal)) { word = word[..^tail.Length]; break; }
        return word.Length > 5 ? word[..4] + "…" : word;
    }

    /// <summary>Modules most steps touch (a database, a bus everyone configures): shown once, not as a badge on every row.</summary>
    public readonly HashSet<string> Hubs = new();

    double PlaceModules(MapData d, double top)
    {
        int steps = Math.Max(1, d.Nodes.Count);
        foreach (var m in d.Modules)
            if (d.Users[m.Id].Count >= Math.Max(6, steps * 0.3)) Hubs.Add(m.Id);

        // which column a module docks under: where the steps that use it are. Data counts more than configuration,
        // the main path more than the stages off it, and a bus is pulled towards its devices (and they towards it).
        var own = new Dictionary<string, double[]>();
        foreach (var m in d.Modules)
        {
            var w = new double[Cols];
            foreach (var (step, info) in d.Users[m.Id])
                if (Rows.TryGetValue(step, out var r))
                    w[r.Stage.Col] += (info.How == "配置" ? 0.2 : 1.0) * (r.Stage.Band == 0 ? 1.0 : 0.25);
            own[m.Id] = w;
        }
        var dock = new Dictionary<string, int>();
        var unlinked = new List<Module>();
        foreach (var m in d.Modules)
        {
            var w = (double[])own[m.Id].Clone();
            foreach (var dev in d.Modules.Where(x => x.Via.Contains(m.Id)))
                for (int c = 0; c < Cols; c++) w[c] += 1.0 * own[dev.Id][c];
            foreach (var bus in m.Via)
                if (own.TryGetValue(bus, out var bw))
                    for (int c = 0; c < Cols; c++) w[c] += 0.4 * bw[c];
            if (w.Max() > 0) dock[m.Id] = Array.IndexOf(w, w.Max());
            else unlinked.Add(m);
        }
        // a device with no steps of its own sits with its bus, and the other way round
        foreach (var m in unlinked.ToList())
        {
            var partner = m.Via.FirstOrDefault(dock.ContainsKey) ?? d.Modules.FirstOrDefault(x => x.Via.Contains(m.Id) && dock.ContainsKey(x.Id))?.Id;
            if (partner != null) { dock[m.Id] = dock[partner]; unlinked.Remove(m); }
        }
        // modules nothing uses: the first column with no dock, else one more column
        foreach (var m in unlinked) dock[m.Id] = UnlinkedDock;

        Bands.Add(new BandBox { Title = Tr.T("layout-interface-modules"), At = new Point(Margin, top) });
        double y0 = top + BandTitleH + ChannelH, bottom = y0;
        for (int c = 0; c < Cols; c++)
        {
            var mine = d.Modules.Where(m => dock[m.Id] == c).ToList();
            if (mine.Count == 0) continue;
            // rows: a bus on the left with its devices down the right; plain modules two to a row
            var heads = mine.Where(m => !m.Via.Any(v => mine.Any(x => x.Id == v)))
                            .OrderByDescending(m => mine.Count(x => x.Via.Contains(m.Id)) > 0)
                            .ThenByDescending(m => d.Users[m.Id].Count).ThenBy(m => d.Rank[m.Id]).ToList();
            var slots = new List<(Module M, int Row, int Col)>();
            int row = 0;
            bool rightFree = false;
            foreach (var h in heads)
            {
                var devs = mine.Where(m => m.Via.Contains(h.Id) && !slots.Any(s => s.M == m)).ToList();
                if (devs.Count == 0 && rightFree) { slots.Add((h, row - 1, 1)); rightFree = false; continue; }
                slots.Add((h, row, 0));
                if (devs.Count == 0) { rightFree = true; row++; continue; }
                rightFree = false;
                foreach (var dv in devs) slots.Add((dv, row++, 1));
            }
            foreach (var m in mine.Where(m => !slots.Any(s => s.M == m)))
            {
                if (rightFree) { slots.Add((m, row - 1, 1)); rightFree = false; }
                else { slots.Add((m, row++, 0)); rightFree = true; }
            }
            double x = ColLeft(c);
            foreach (var (m, r, k) in slots)
            {
                var rect = new Rect(x + k * (ModW + ModGapX), y0 + r * (ModH + ModGapY), ModW, ModH);
                Mods[m.Id] = new ModBox { M = m, R = rect, Dock = c, Device = m.Via.Count > 0, Short = ShortName(m), Hub = Hubs.Contains(m.Id) };
                bottom = Math.Max(bottom, rect.Bottom);
            }
            var rows = slots.Max(s => s.Row) + 1;
            DockRects[c] = new Rect(x - 10, y0 - 10, CardW + 20, rows * (ModH + ModGapY) - ModGapY + 20);
        }
        if (unlinked.Count > 0)
        {
            DockTitles.Add(Tr.T("layout-used-by-no-step"));
            double top2 = bottom + 64, x0 = ColLeft(0);
            int perRow = Math.Max(2, (int)((ColLeft(Cols - 1) + CardW - x0 + ModGapX) / (ModW + ModGapX)));
            for (int i = 0; i < unlinked.Count; i++)
            {
                var m = unlinked[i];
                var rect = new Rect(x0 + (i % perRow) * (ModW + ModGapX), top2 + (i / perRow) * (ModH + ModGapY), ModW, ModH);
                Mods[m.Id] = new ModBox { M = m, R = rect, Dock = UnlinkedDock, Device = m.Via.Count > 0, Short = ShortName(m) };
                bottom = Math.Max(bottom, rect.Bottom);
            }
            int n = Math.Min(perRow, unlinked.Count);
            DockRects[UnlinkedDock] = new Rect(x0 - 10, top2 - 10, n * (ModW + ModGapX) - ModGapX + 20, ((unlinked.Count + perRow - 1) / perRow) * (ModH + ModGapY) - ModGapY + 20);
        }
        return bottom;
    }

    public const int UnlinkedDock = 999;

    /// <summary>
    /// Room between the interface band's title and its docks. The lines into the docks run along up to seven lanes 18 to 48
    /// above the docks; with this room the highest lane stays under the title down to half size. A line's label is kept off
    /// the title where it is drawn.
    /// </summary>
    public const double ChannelH = 56;

    // ---------------------------------------------------------------- routing

    static List<Point> Ortho(params Point[] pts)
    {
        var list = new List<Point>();
        foreach (var p in pts)
            if (list.Count == 0 || Math.Abs(list[^1].X - p.X) > 0.1 || Math.Abs(list[^1].Y - p.Y) > 0.1) list.Add(p);
        return list;
    }

    void RouteFlow(MapData d, List<(FlowRef l, string kind)> jumps, double mainTop)
    {
        // handoffs: header to header along the main row, label in the gutter
        var mains = Stages.Where(s => s.Band == 0).OrderBy(s => s.Col).ToList();
        for (int i = 0; i + 1 < mains.Count; i++)
        {
            var a = mains[i]; var b = mains[i + 1];
            double hy = a.Header.Y + 24;
            Flow.Add(new Route
            {
                Kind = "handoff", Source = a.S.Id, Target = b.S.Id, Label = a.S.Handoff,
                Pts = Ortho(new Point(a.R.Right, hy), new Point(b.R.Left, hy)),
                LabelAt = new Point((a.R.Right + b.R.Left) / 2, hy + 10), LabelAbove = false,
            });
        }
        // loops and links inside one stage: an arc down the left edge of the card
        foreach (var (l, kind) in d.Doc.Loops.Select(l => (l, "loop")).Concat(d.Doc.Links.Select(l => (l, "link"))))
        {
            if (StageKey(d, l.From) != StageKey(d, l.To)) continue;
            if (!StageById.TryGetValue(StageKey(d, l.From), out var s) || s.Rows.Count == 0) continue;
            var from = Rows.TryGetValue(l.From, out var fr) ? fr : s.Rows[^1];
            var to = Rows.TryGetValue(l.To, out var tr) ? tr : s.Rows[0];
            double x = s.R.Left - 16;
            // Its label goes to the left of the arc, in the margin or the gap before this column, so it never covers the ids.
            double room = (s.Col == 0 ? Margin : Gap) - 16 - 8;
            Flow.Add(new Route
            {
                Kind = kind, Source = from.Id, Target = to.Id, Label = l.Label, Dashed = true,
                Pts = Ortho(new Point(s.R.Left, from.Cy), new Point(x, from.Cy), new Point(x, to.Cy), new Point(s.R.Left, to.Cy)),
                LabelAt = new Point(x - 6, (from.Cy + to.Cy) / 2), Beside = true, Room = room,
            });
        }
        // links into the next stage: from the end of one stage to the start of the next is the handoff itself, so it
        // only names it; any other pair of steps gets a forward S through the gutter
        int forward = 0;
        foreach (var (l, kind) in jumps.Where(x => NextStage(d, x.l)))
        {
            if (!StageById.TryGetValue(StageKey(d, l.From), out var a) || !StageById.TryGetValue(StageKey(d, l.To), out var b)) continue;
            var fromRow = Rows.TryGetValue(l.From, out var fr0) ? fr0 : null;
            var toRow = Rows.TryGetValue(l.To, out var tr0) ? tr0 : null;
            bool fromEnd = fromRow == null || a.S.Parallel || a.Rows.LastOrDefault() == fromRow;
            bool toStart = toRow == null || b.S.Parallel || b.Rows.FirstOrDefault() == toRow;
            var handoff = Flow.FirstOrDefault(r => r.Kind == "handoff" && r.Source == a.S.Id && r.Target == b.S.Id);
            if (handoff != null && fromEnd && toStart)
            {
                if (!string.IsNullOrEmpty(l.Label) && handoff.Label != l.Label)
                    handoff.Label = string.IsNullOrEmpty(handoff.Label) ? l.Label : $"{handoff.Label} · {l.Label}";
                continue;
            }
            double sy = fromRow?.Cy ?? a.Header.Y + 24, ty = toRow?.Cy ?? b.Header.Y + 24;
            double gx = a.R.Right + Gap * 0.62 + (forward++ % 3) * 8;
            Flow.Add(new Route
            {
                Kind = kind, Source = fromRow?.Id ?? a.S.Id, Target = toRow?.Id ?? b.Rows.FirstOrDefault()?.Id ?? b.S.Id,
                Label = l.Label, Dashed = true,
                Pts = Ortho(new Point(a.R.Right, sy), new Point(gx, sy), new Point(gx, ty), new Point(b.R.Left, ty)),
                LabelAt = new Point((a.R.Right + b.R.Left) / 2, (sy + ty) / 2), Gutter = true,
            });
        }
        // loops back, and links that skip ahead or cross bands: up the source's right gutter, along a channel above
        // the main row, down into the target
        int track = 0;
        foreach (var (l, kind) in jumps.Where(x => !NextStage(d, x.l)))
        {
            var fs = StageKey(d, l.From);
            var ts = StageKey(d, l.To);
            if (!StageById.TryGetValue(fs, out var a) || !StageById.TryGetValue(ts, out var b)) continue;
            var from = Rows.TryGetValue(l.From, out var fr) ? fr : a.Rows.LastOrDefault();
            double sy = from?.Cy ?? a.Header.Y + 24;
            double cy = mainTop - 14 - track * 16;
            double sx = a.R.Right + 6;
            double tx = (Rows.TryGetValue(l.To, out var tr) ? tr.R.Left : b.R.Left) + 30;
            double ty = Rows.TryGetValue(l.To, out var tr2) && tr2.Index > 0 ? tr2.R.Top : b.R.Top;
            if (b.Band == 1) ty = b.R.Top;
            Flow.Add(new Route
            {
                Kind = kind, Source = from?.Id ?? a.S.Id, Target = Rows.ContainsKey(l.To) ? l.To : b.Rows.FirstOrDefault()?.Id ?? b.S.Id,
                Label = l.Label, Dashed = true,
                Pts = Ortho(new Point(a.R.Right, sy), new Point(sx, sy), new Point(sx, cy), new Point(tx, cy), new Point(tx, ty)),
                LabelAt = new Point((sx + tx) / 2, cy), LabelAbove = true,
            });
            track++;
        }
        // exits: a short stub out of the bottom of the stage
        int k = 0;
        foreach (var e in d.Doc.Exits)
        {
            if (!StageById.TryGetValue(StageKey(d, e.From), out var s)) continue;
            var from = Rows.TryGetValue(e.From, out var fr) ? fr : null;
            double x = s.R.Right - 46 - (k++ % 2) * 70;
            double y0 = from?.R.Bottom ?? s.R.Bottom;
            Flow.Add(new Route
            {
                Kind = "exit", Source = from?.Id ?? s.S.Id, Target = "", Label = e.Label, How = e.Note,
                Pts = Ortho(new Point(x, s.R.Bottom), new Point(x, s.R.Bottom + 26)),
                LabelAt = new Point(x, s.R.Bottom + 38),
            });
        }
    }

    void RouteUses(MapData d)
    {
        if (Mods.Count == 0) return;
        double docksTop = Mods.Values.Min(m => m.R.Top);
        // one trunk lane per module in each gutter, one channel lane per module above the docks
        var trunkSlot = new Dictionary<(int Col, int Band, string Mod), int>();
        var chanSlot = new Dictionary<string, int>();
        var order = Mods.Values.OrderBy(m => m.Dock).ThenBy(m => m.R.X).ThenBy(m => m.R.Y).Select(m => m.M.Id).ToList();
        for (int i = 0; i < order.Count; i++) chanSlot[order[i]] = i % 7;
        var arrivals = new Dictionary<string, int>();
        foreach (var (step, mods) in d.Doc.Resolved.Links.OrderBy(kv => d.Rank.GetValueOrDefault(kv.Key)))
        {
            if (!Rows.TryGetValue(step, out var row)) continue;
            foreach (var (mid, info) in mods.OrderBy(kv => chanSlot.GetValueOrDefault(kv.Key)))
            {
                if (!Mods.TryGetValue(mid, out var mb)) continue;
                var key = (row.Stage.Col, row.Stage.Band, mid);
                if (!trunkSlot.TryGetValue(key, out var ts))
                {
                    ts = trunkSlot.Keys.Count(k => k.Col == row.Stage.Col);
                    trunkSlot[key] = ts;
                }
                double gx = row.Stage.R.Right + 16 + (ts % 9) * 7;
                double cy = docksTop - 18 - chanSlot.GetValueOrDefault(mid) * 5;
                int n = arrivals.GetValueOrDefault(mid);
                arrivals[mid] = n + 1;
                bool inbound = MapData.Inbound.Contains(info.How);
                List<Point> pts;
                double descent;
                if (mb.R.Top - docksTop < 1 || mb.Dock == UnlinkedDock)
                {
                    // first row of a dock: straight down into the top of the chip
                    descent = mb.Cx + ((n % 5) - 2) * 6;
                    pts = Ortho(new Point(row.R.Right, row.Cy), new Point(gx, row.Cy), new Point(gx, cy), new Point(descent, cy), new Point(descent, mb.R.Top));
                }
                else
                {
                    // deeper rows: down the gap between the dock's two columns, then into the side of the chip
                    descent = ColLeft(mb.Dock) + ModW + ModGapX / 2 + ((n % 3) - 1) * 2;
                    var side = mb.R.X < descent ? mb.R.Right : mb.R.Left;
                    double yIn = mb.R.Y + ModH / 2 + ((n % 3) - 1) * 5;
                    pts = Ortho(new Point(row.R.Right, row.Cy), new Point(gx, row.Cy), new Point(gx, cy), new Point(descent, cy), new Point(descent, yIn), new Point(side, yIn));
                }
                Uses[(step, mid)] = new Route
                {
                    Kind = "uses", Source = step, Target = mid, How = info.How, Label = MapData.HowShown(info.How),
                    Pts = pts, LabelAt = new Point(descent, cy), ArrowEnd = !inbound, ArrowStart = inbound,
                };
            }
        }
    }

    void RouteVia(MapData d, double modBottom)
    {
        int lane = 0;
        foreach (var mb in Mods.Values)
            foreach (var bus in mb.M.Via)
            {
                if (!Mods.TryGetValue(bus, out var b)) continue;
                List<Point> pts;
                Point label;
                double midY = mb.R.Y + ModH / 2;
                if (mb.Dock == b.Dock && Math.Abs(mb.R.Y - b.R.Y) < 1)
                {
                    var (l, r) = mb.R.X > b.R.X ? (b, mb) : (mb, b);
                    pts = Ortho(new Point(mb == r ? r.R.Left : l.R.Right, midY), new Point(mb == r ? l.R.Right : r.R.Left, midY));
                    label = new Point((l.R.Right + r.R.Left) / 2, midY);
                }
                else if (mb.Dock == b.Dock && mb.R.Y > b.R.Y)
                {
                    // a further device under its bus: in from the left, up the bus's centre line
                    pts = Ortho(new Point(mb.R.Left, midY), new Point(b.Cx, midY), new Point(b.Cx, b.R.Bottom));
                    label = new Point(b.Cx, midY);
                }
                else
                {
                    double y = modBottom + 16 + (lane++ % 4) * 7;
                    pts = Ortho(new Point(mb.Cx, mb.R.Bottom), new Point(mb.Cx, y), new Point(b.Cx, y), new Point(b.Cx, b.R.Bottom));
                    label = new Point((mb.Cx + b.Cx) / 2, y);
                }
                Flow.Add(new Route { Kind = "via", Source = mb.M.Id, Target = bus, Label = Tr.T("details-via"), Pts = pts, LabelAt = label, Dashed = true, ArrowEnd = true, Far = mb.Dock != b.Dock });
            }
    }
}
