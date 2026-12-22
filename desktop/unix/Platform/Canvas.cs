// The part of Win2D that the map uses, drawn with Skia. The map's own drawing code is the same file on every system.
using System.Numerics;
using ArchMap;
using HarfBuzzSharp;
using Microsoft.Graphics.Canvas.Geometry;
using Microsoft.Graphics.Canvas.Text;
using Microsoft.UI.Xaml.Controls;
using SkiaSharp;
using SkiaSharp.HarfBuzz;
using Uno.WinUI.Graphics2DSK;
using Windows.Foundation;
using Color = Windows.UI.Color;

namespace Microsoft.Graphics.Canvas
{
    public interface ICanvasResourceCreator { }

    public enum CanvasEdgeBehavior { Clamp, Wrap }

    public sealed class CanvasDevice
    {
        /// <summary>Skia sets drawing up again by itself.</summary>
        public bool IsDeviceLost(int hresult) => false;
    }

    static class Convert
    {
        public static SKColor Sk(this Color c) => new(c.R, c.G, c.B, c.A);
        public static SKRect Sk(this Rect r) => new((float)r.Left, (float)r.Top, (float)r.Right, (float)r.Bottom);
        public static SKPoint Sk(this Vector2 v) => new(v.X, v.Y);
        public static SKMatrix Sk(this Matrix3x2 m) => new(m.M11, m.M21, m.M31, m.M12, m.M22, m.M32, 0, 0, 1);
    }

    /// <summary>One picture being drawn. <see cref="Transform"/> is relative to where the element is on screen.</summary>
    public sealed class CanvasDrawingSession : ICanvasResourceCreator, IDisposable
    {
        readonly SKCanvas canvas;
        readonly Action? done;
        readonly int depth;
        readonly SKPaint fill = new() { IsAntialias = true, Style = SKPaintStyle.Fill };
        readonly SKPaint line = new() { IsAntialias = true, Style = SKPaintStyle.Stroke };
        Matrix3x2 transform = Matrix3x2.Identity;

        internal CanvasDrawingSession(SKCanvas canvas, Action? done = null)
        {
            this.canvas = canvas;
            this.done = done;
            depth = canvas.Save();
            canvas.Save();
        }

        public CanvasTextAntialiasing TextAntialiasing { get; set; }

        public Matrix3x2 Transform
        {
            get => transform;
            set
            {
                transform = value;
                canvas.Restore();
                canvas.Save();
                var m = value.Sk();
                canvas.Concat(in m);
            }
        }

        SKPaint Fill(Color c) { fill.Color = c.Sk(); return fill; }

        SKPaint Line(Color c, float width, CanvasStrokeStyle? style)
        {
            line.Color = c.Sk();
            line.StrokeWidth = width;
            line.StrokeCap = style?.StartCap == CanvasCapStyle.Round || style?.DashCap == CanvasCapStyle.Round ? SKStrokeCap.Round : SKStrokeCap.Butt;
            line.StrokeJoin = style?.LineJoin == CanvasLineJoin.Round ? SKStrokeJoin.Round : SKStrokeJoin.Miter;
            line.PathEffect = style?.Effect(width);
            return line;
        }

        public void Clear(Color c) => canvas.Clear(c.Sk());
        public void FillCircle(float x, float y, float r, Color c) => canvas.DrawCircle(x, y, r, Fill(c));
        public void DrawCircle(float x, float y, float r, Color c, float width) => canvas.DrawCircle(x, y, r, Line(c, width, null));
        public void FillRectangle(Rect r, Color c) => canvas.DrawRect(r.Sk(), Fill(c));
        public void DrawRectangle(Rect r, Color c, float width) => canvas.DrawRect(r.Sk(), Line(c, width, null));
        public void FillRoundedRectangle(Rect r, float rx, float ry, Color c) => canvas.DrawRoundRect(r.Sk(), rx, ry, Fill(c));
        public void DrawRoundedRectangle(Rect r, float rx, float ry, Color c, float width = 1, CanvasStrokeStyle? style = null) =>
            canvas.DrawRoundRect(r.Sk(), rx, ry, Line(c, width, style));
        public void DrawLine(Vector2 a, Vector2 b, Color c, float width = 1, CanvasStrokeStyle? style = null) =>
            canvas.DrawLine(a.Sk(), b.Sk(), Line(c, width, style));
        public void DrawLine(float x1, float y1, float x2, float y2, Color c, float width = 1, CanvasStrokeStyle? style = null) =>
            canvas.DrawLine(x1, y1, x2, y2, Line(c, width, style));
        public void DrawGeometry(CanvasGeometry g, Color c, float width, CanvasStrokeStyle? style = null) => canvas.DrawPath(g.Path, Line(c, width, style));
        public void FillGeometry(CanvasGeometry g, Color c) => canvas.DrawPath(g.Path, Fill(c));

        public void FillRectangle(float x, float y, float w, float h, Brushes.CanvasImageBrush brush)
        {
            using var shader = brush.Shader();
            using var paint = new SKPaint { Shader = shader };
            canvas.DrawRect(x, y, w, h, paint);
        }

        public void DrawText(string? text, Rect at, Color c, CanvasTextFormat format)
        {
            if (string.IsNullOrEmpty(text) || at.Width <= 0) return;
            using var layout = new CanvasTextLayout(this, text, format, (float)at.Width, (float)at.Height);
            layout.Draw(canvas, (float)at.X, (float)at.Y, Fill(c));
        }

        public void Dispose()
        {
            canvas.RestoreToCount(depth);
            line.PathEffect = null;
            fill.Dispose();
            line.Dispose();
            done?.Invoke();
        }
    }

    /// <summary>A small picture drawn once and used again, at twice its size so it stays sharp on dense screens.</summary>
    public sealed class CanvasRenderTarget(ICanvasResourceCreator creator, float width, float height) : IDisposable
    {
        internal const int Density = 2;
        readonly SKSurface surface = SKSurface.Create(new SKImageInfo((int)(width * Density), (int)(height * Density), SKColorType.Rgba8888, SKAlphaType.Premul));

        public CanvasDrawingSession CreateDrawingSession()
        {
            _ = creator;
            surface.Canvas.ResetMatrix();
            surface.Canvas.Scale(Density);
            return new CanvasDrawingSession(surface.Canvas);
        }

        internal SKImage Image() => surface.Snapshot();
        public void Dispose() => surface.Dispose();
    }
}

namespace Microsoft.Graphics.Canvas.Brushes
{
    public sealed class CanvasImageBrush(ICanvasResourceCreator creator, CanvasRenderTarget source) : IDisposable
    {
        readonly SKImage image = source.Image();
        readonly ICanvasResourceCreator owner = creator;
        public CanvasEdgeBehavior ExtendX { get; set; }
        public CanvasEdgeBehavior ExtendY { get; set; }
        public Matrix3x2 Transform { get; set; } = Matrix3x2.Identity;

        internal SKShader Shader()
        {
            static SKShaderTileMode Tile(CanvasEdgeBehavior e) => e == CanvasEdgeBehavior.Wrap ? SKShaderTileMode.Repeat : SKShaderTileMode.Clamp;
            _ = owner;
            var m = (Matrix3x2.CreateScale(1f / CanvasRenderTarget.Density) * Transform).Sk();
            return image.ToShader(Tile(ExtendX), Tile(ExtendY), new SKSamplingOptions(SKFilterMode.Linear), m);
        }

        public void Dispose() => image.Dispose();
    }
}

namespace Microsoft.Graphics.Canvas.Geometry
{
    public enum CanvasCapStyle { Flat, Square, Round, Triangle }
    public enum CanvasLineJoin { Miter, Bevel, Round }
    public enum CanvasFigureLoop { Open, Closed }

    public sealed class CanvasStrokeStyle
    {
        public float[] CustomDashStyle { get; set; } = [];
        public CanvasCapStyle DashCap { get; set; }
        public CanvasCapStyle StartCap { get; set; }
        public CanvasCapStyle EndCap { get; set; }
        public CanvasLineJoin LineJoin { get; set; }
        readonly Dictionary<float, SKPathEffect> effects = [];

        /// <summary>Dashes count in line widths. Lines keep a few widths, so each pattern is made once.</summary>
        internal SKPathEffect? Effect(float width)
        {
            if (CustomDashStyle.Length == 0) return null;
            var key = MathF.Round(width * 20) / 20;
            if (key <= 0) return null;
            if (effects.TryGetValue(key, out var known)) return known;
            return effects[key] = SKPathEffect.CreateDash(CustomDashStyle.Select(d => d * key).ToArray(), 0);
        }
    }

    public sealed class CanvasPathBuilder(ICanvasResourceCreator creator) : IDisposable
    {
        readonly SKPathBuilder path = new();
        public void BeginFigure(Vector2 p) { _ = creator; path.MoveTo(p.Sk()); }
        public void AddLine(Vector2 p) => path.LineTo(p.Sk());
        public void AddQuadraticBezier(Vector2 control, Vector2 end) => path.QuadTo(control.Sk(), end.Sk());
        public void EndFigure(CanvasFigureLoop loop) { if (loop == CanvasFigureLoop.Closed) path.Close(); }
        internal SKPath Detach() => path.Detach();
        public void Dispose() => path.Dispose();
    }

    public sealed class CanvasGeometry : IDisposable
    {
        internal SKPath Path { get; }
        CanvasGeometry(SKPath path) => Path = path;
        public static CanvasGeometry CreatePath(CanvasPathBuilder builder) => new(builder.Detach());
        public static CanvasGeometry CreatePolygon(ICanvasResourceCreator creator, Vector2[] points)
        {
            using var b = new CanvasPathBuilder(creator);
            b.BeginFigure(points[0]);
            foreach (var p in points.Skip(1)) b.AddLine(p);
            b.EndFigure(CanvasFigureLoop.Closed);
            return new(b.Detach());
        }
        public void Dispose() => Path.Dispose();
    }
}

namespace Microsoft.Graphics.Canvas.Text
{
    public enum CanvasTextAntialiasing { Auto, ClearType, Grayscale, Aliased }
    public enum CanvasWordWrapping { Wrap, NoWrap }
    public enum CanvasTextTrimmingGranularity { None, Character, Word }
    public enum CanvasTrimmingSign { None, Ellipsis }
    public enum CanvasHorizontalAlignment { Left, Right, Center, Justified }
    public enum CanvasVerticalAlignment { Top, Bottom, Center }
    [Flags] public enum CanvasDrawTextOptions { Default = 0, EnableColorFont = 4 }

    public sealed class CanvasTextFormat
    {
        public string FontFamily { get; set; } = "";
        public float FontSize { get; set; } = 14;
        public string LocaleName { get; set; } = "";
        public global::Windows.UI.Text.FontWeight FontWeight { get; set; } = new() { Weight = 400 };
        public CanvasWordWrapping WordWrapping { get; set; }
        public CanvasTextTrimmingGranularity TrimmingGranularity { get; set; }
        public CanvasTrimmingSign TrimmingSign { get; set; }
        public CanvasHorizontalAlignment HorizontalAlignment { get; set; }
        public CanvasVerticalAlignment VerticalAlignment { get; set; }
        public CanvasDrawTextOptions Options { get; set; }
    }

    /// <summary>
    /// One piece of text laid out in a box: the right font for every script, Arabic joined and read from the right, lines
    /// broken between words, and an ellipsis where a line does not fit.
    /// </summary>
    public sealed class CanvasTextLayout : IDisposable
    {
        readonly record struct Piece(string Text, SKTypeface Face, bool Rtl, float Width);

        readonly CanvasTextFormat format;
        readonly float boxWidth, boxHeight, lineHeight, ascent;
        readonly List<(string Text, float Width)> lines = [];

        public Rect LayoutBounds { get; }

        public CanvasTextLayout(ICanvasResourceCreator creator, string text, CanvasTextFormat format, float width, float height)
        {
            _ = creator;
            this.format = format;
            (boxWidth, boxHeight) = (width, height);
            using (var font = Fonts.Font(Fonts.Usual(format), format.FontSize))
            {
                font.GetFontMetrics(out var m);
                (ascent, lineHeight) = (-m.Ascent, m.Descent - m.Ascent + m.Leading);
            }
            foreach (var paragraph in text.Replace("\r", "").Split('\n'))
                if (format.WordWrapping == CanvasWordWrapping.Wrap) Break(paragraph);
                else lines.Add(Fit(paragraph));
            var w = lines.Max(l => l.Width);
            var h = lines.Count * lineHeight;
            LayoutBounds = new Rect(Left(w), Top(h), w, h);
        }

        float Left(float w) => format.HorizontalAlignment switch
        {
            CanvasHorizontalAlignment.Center => (boxWidth - w) / 2,
            CanvasHorizontalAlignment.Right => boxWidth - w,
            _ => 0,
        };

        float Top(float h) => format.VerticalAlignment switch
        {
            CanvasVerticalAlignment.Center => (boxHeight - h) / 2,
            CanvasVerticalAlignment.Bottom => boxHeight - h,
            _ => 0,
        };

        float Measure(string text) => Fonts.Width(format, text);

        /// <summary>The line itself, or as much of it as fits before an ellipsis.</summary>
        (string, float) Fit(string text)
        {
            var full = Measure(text);
            if (full <= boxWidth + 0.5f || format.TrimmingGranularity == CanvasTextTrimmingGranularity.None) return (text, full);
            var ends = System.Globalization.StringInfo.ParseCombiningCharacters(text);
            int lo = 0, hi = ends.Length - 1;
            while (lo < hi)
            {
                var mid = (lo + hi + 1) / 2;
                if (Measure(text[..ends[mid]].TrimEnd() + "…") <= boxWidth) lo = mid; else hi = mid - 1;
            }
            var cut = (ends.Length == 0 ? "" : text[..ends[lo]].TrimEnd()) + "…";
            return (cut, Measure(cut));
        }

        static bool Wide(char c) => c is >= '\u2E80' and <= '\u9FFF' or >= '\uF900' and <= '\uFAFF' or >= '\uFF00' and <= '\uFFEF';

        /// <summary>Lines break after spaces and hyphens and around Chinese characters; a longer word breaks anywhere.</summary>
        void Break(string text)
        {
            const string NotFirst = "，。、；：！？）》」』】”’,.;:!?)]}…";
            int start = 0, good = -1;
            for (int i = 1; i <= text.Length; i++)
            {
                if (i < text.Length && char.IsLowSurrogate(text[i])) continue;
                if (Measure(text[start..i].TrimEnd()) > boxWidth && i - start > 1)
                {
                    var at = good > start ? good : i - 1;
                    if (char.IsLowSurrogate(text[at]) && at - 1 > start) at--;
                    var line = text[start..at].TrimEnd();
                    lines.Add((line, Measure(line)));
                    while (at < text.Length && text[at] == ' ') at++;
                    (start, good, i) = (at, -1, at);
                    continue;
                }
                if (i < text.Length && (text[i - 1] is ' ' or '-' or '/' || (Wide(text[i - 1]) || Wide(text[i])) && !NotFirst.Contains(text[i]))) good = i;
            }
            var rest = text[Math.Min(start, text.Length)..].TrimEnd();
            if (rest.Length > 0 || lines.Count == 0) lines.Add((rest, Measure(rest)));
        }

        internal void Draw(SKCanvas canvas, float x, float y, SKPaint paint)
        {
            var top = y + Top(lines.Count * lineHeight);
            // Text that needs more lines than the box holds stays inside it, as DirectWrite's trimming does.
            var clip = lines.Count > 1 && lines.Count * lineHeight > boxHeight + 1;
            if (clip) { canvas.Save(); canvas.ClipRect(new SKRect(x, y, x + boxWidth, y + boxHeight)); top = y; }
            foreach (var (text, width) in lines)
            {
                Fonts.Draw(canvas, format, text, x + Left(width), top + ascent, paint);
                top += lineHeight;
            }
            if (clip) canvas.Restore();
        }

        public void Dispose() { }
    }

    /// <summary>Picks fonts and shapes text. Everything is made once and kept: the map asks for the same words every frame.</summary>
    static class Fonts
    {
        sealed record Glyphs(SKTextBlob? Blob, float X);
        sealed record Shaped(Glyphs[] Parts, float Width);

        static readonly Dictionary<(string Family, int Weight), SKTypeface> main = [];
        static readonly Dictionary<(int Block, int Weight, string Locale), SKTypeface?> fallback = [];
        static readonly Dictionary<SKTypeface, SKShaper> shapers = [];
        static readonly Dictionary<(string, float, int, string), Shaped> shaped = [];

        const string Icons = "Segoe Fluent Icons";

        public static SKTypeface Usual(CanvasTextFormat f)
        {
            var key = (f.FontFamily == Icons ? Icons : "", (int)f.FontWeight.Weight);
            if (main.TryGetValue(key, out var face)) return face;
            face = f.FontFamily == Icons ? SKTypeface.FromFile(Os.IconFont) : null;
            foreach (var family in Os.TextFonts)
            {
                if (face != null) break;
                var found = SKFontManager.Default.MatchFamily(family, Style(key.Item2));
                if (found != null && string.Equals(found.FamilyName, family, StringComparison.OrdinalIgnoreCase)) face = found;
            }
            return main[key] = face ?? SKTypeface.Default;
        }

        static SKFontStyle Style(int weight) => new(weight, (int)SKFontStyleWidth.Normal, SKFontStyleSlant.Upright);

        public static SKFont Font(SKTypeface face, float size) =>
            new(face, size) { Edging = SKFontEdging.Antialias, Subpixel = true, Hinting = SKFontHinting.Slight };

        static SKTypeface For(int rune, CanvasTextFormat f, SKTypeface usual)
        {
            if (usual.ContainsGlyph(rune)) return usual;
            var key = (rune, (int)f.FontWeight.Weight, f.LocaleName);
            if (!fallback.TryGetValue(key, out var face))
                fallback[key] = face = SKFontManager.Default.MatchCharacter(null, Style(f.FontWeight.Weight), f.LocaleName.Length > 0 ? [f.LocaleName] : [], rune);
            return face ?? usual;
        }

        static bool Rtl(int c) => c is >= 0x0590 and <= 0x08FF or >= 0xFB1D and <= 0xFDFF or >= 0xFE70 and <= 0xFEFF;
        static bool Strong(System.Text.Rune r) => System.Text.Rune.IsLetter(r);

        /// <summary>
        /// Stretches in one direction and one font, in the order they are drawn. The map reads from the left in every
        /// language, so a line starts there; an Arabic stretch, with the numbers and spaces inside it, runs the other way.
        /// </summary>
        static List<(string Text, SKTypeface Face, bool Rtl)> Pieces(CanvasTextFormat f, string text)
        {
            var usual = Usual(f);
            var runes = text.EnumerateRunes().ToList();
            var rtl = new bool[runes.Count];
            for (int i = 0; i < runes.Count; i++)
            {
                if (!Rtl(runes[i].Value)) continue;
                var end = i;
                for (int j = i + 1; j < runes.Count && !(Strong(runes[j]) && !Rtl(runes[j].Value)); j++)
                    if (Rtl(runes[j].Value)) end = j;
                for (; i <= end; i++) rtl[i] = true;
                i = end;
            }
            var result = new List<(string, SKTypeface, bool)>();
            for (int i = 0; i < runes.Count;)
            {
                var stop = i;
                while (stop < runes.Count && rtl[stop] == rtl[i]) stop++;
                var run = new List<(string, SKTypeface, bool)>();
                for (int k = i; k < stop;)
                {
                    bool Number(int at) => rtl[at] && (System.Text.Rune.IsDigit(runes[at]) ||
                        at > i && at + 1 < stop && runes[at].Value is '.' or ',' or ':' && System.Text.Rune.IsDigit(runes[at - 1]) && System.Text.Rune.IsDigit(runes[at + 1]));
                    var number = Number(k);
                    var face = For(runes[k].Value, f, usual);
                    var s = new System.Text.StringBuilder();
                    while (k < stop && Number(k) == number)
                    {
                        // Spaces and marks stay with the font around them, so words are not cut.
                        var needs = System.Text.Rune.IsLetterOrDigit(runes[k]) || !face.ContainsGlyph(runes[k].Value);
                        if (s.Length > 0 && needs && For(runes[k].Value, f, usual) != face && !Mark(runes[k])) break;
                        s.Append(runes[k++].ToString());
                    }
                    run.Add((s.ToString(), face, rtl[i] && !number));
                }
                if (rtl[i]) run.Reverse();
                result.AddRange(run);
                i = stop;
            }
            return result;
        }

        static bool Mark(System.Text.Rune r) => System.Text.Rune.GetUnicodeCategory(r) is
            System.Globalization.UnicodeCategory.NonSpacingMark or System.Globalization.UnicodeCategory.EnclosingMark or System.Globalization.UnicodeCategory.Format;

        static Shaped Shape(CanvasTextFormat f, string text)
        {
            var key = (text, f.FontSize, f.FontWeight.Weight + (f.FontFamily == Icons ? 10_000 : 0), f.LocaleName);
            if (shaped.TryGetValue(key, out var known)) return known;
            if (shaped.Count > 8000)
            {
                foreach (var old in shaped.Values) foreach (var part in old.Parts) part.Blob?.Dispose();
                shaped.Clear();
            }
            var parts = new List<Glyphs>();
            float x = 0;
            foreach (var (piece, face, rtl) in Pieces(f, text))
            {
                if (!shapers.TryGetValue(face, out var shaper)) shapers[face] = shaper = new SKShaper(face);
                using var font = Font(face, f.FontSize);
                using var buffer = new HarfBuzzSharp.Buffer();
                buffer.AddUtf16(piece);
                buffer.GuessSegmentProperties();
                buffer.Direction = rtl ? Direction.RightToLeft : Direction.LeftToRight;
                var result = shaper.Shape(buffer, font);
                using var blob = new SKTextBlobBuilder();
                if (result.Codepoints.Length > 0)
                    blob.AddPositionedRun(result.Codepoints.Select(c => (ushort)c).ToArray(), font, result.Points);
                parts.Add(new(blob.Build(), x));
                x += result.Width;
            }
            return shaped[key] = new([.. parts], x);
        }

        public static float Width(CanvasTextFormat f, string text) => text.Length == 0 ? 0 : Shape(f, text).Width;

        public static void Draw(SKCanvas canvas, CanvasTextFormat f, string text, float x, float y, SKPaint paint)
        {
            if (text.Length == 0) return;
            foreach (var part in Shape(f, text).Parts)
                if (part.Blob != null) canvas.DrawText(part.Blob, x + part.X, y, paint);
        }
    }
}

namespace Microsoft.Graphics.Canvas.UI.Xaml
{
    public sealed class CanvasDrawEventArgs(CanvasDrawingSession session) : EventArgs
    {
        public CanvasDrawingSession DrawingSession { get; } = session;
    }

    public sealed class CanvasCreateResourcesEventArgs : EventArgs;

    /// <summary>An element that draws itself. A Grid around the Skia surface, so it takes the pointer over empty parts too.</summary>
    public sealed partial class CanvasControl : Grid, ICanvasResourceCreator
    {
        sealed partial class Surface(CanvasControl owner) : SKCanvasElement
        {
            protected override void RenderOverride(SKCanvas canvas, Size area) => owner.Paint(canvas);
        }

        readonly Surface surface;
        bool created;

        public CanvasControl()
        {
            Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent);
            surface = new Surface(this);
            Children.Add(surface);
        }

        public CanvasDevice Device { get; } = new();
        public Color ClearColor { get; set; }
        public event TypedEventHandler<CanvasControl, CanvasDrawEventArgs>? Draw;
        public event TypedEventHandler<CanvasControl, CanvasCreateResourcesEventArgs>? CreateResources;

        public void Invalidate() => surface.Invalidate();

        void Paint(SKCanvas canvas)
        {
            if (!created) { created = true; CreateResources?.Invoke(this, new()); }
            using var session = new CanvasDrawingSession(canvas);
            if (ClearColor.A > 0) session.Clear(ClearColor);
            Draw?.Invoke(this, new(session));
        }
    }
}
