using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;

namespace ArchMap.Ui;

/// <summary>Theme resources for UI built in code, resolved for the element's actual theme (so a live theme switch is right).</summary>
public static class Res
{
    static readonly Windows.UI.ViewManagement.AccessibilitySettings Accessibility = new();
    public static bool HighContrast => Accessibility.HighContrast;

    public static Brush Brush(string key, ElementTheme theme)
    {
        var name = HighContrast ? "HighContrast" : theme == ElementTheme.Light ? "Light" : "Default";
        // System brushes are created on first use, with the colours of the theme Windows uses then. Taking one from the other
        // theme's dictionary left it wrong for the whole app, so failures turned pale pink. Their plain colours have no such state.
        if (name != "HighContrast" && key.EndsWith("Brush") && Find(Application.Current.Resources, key[..^5], name) is Windows.UI.Color colour)
            return new SolidColorBrush(colour);
        if (Find(Application.Current.Resources, key, name) is Brush b) return b;
        return Application.Current.Resources.TryGetValue(key, out var v) && v is Brush bb ? bb : new SolidColorBrush(Microsoft.UI.Colors.Gray);
    }

    static object? Find(ResourceDictionary dict, string key, string theme)
    {
        if (dict.ThemeDictionaries.TryGetValue(theme, out var td) && td is ResourceDictionary rd && rd.TryGetValue(key, out var v)) return v;
        foreach (var md in dict.MergedDictionaries)
            if (Find(md, key, theme) is { } found) return found;
        return null;
    }

    public static Style Style(string key) => (Style)Application.Current.Resources[key];

    public static TextBlock Text(string text, string style = "AppBodyTextBlockStyle", Brush? fg = null, bool wrap = true, bool ui = false)
    {
        var t = new TextBlock { Text = text, Style = Style(style), TextWrapping = wrap ? TextWrapping.Wrap : TextWrapping.NoWrap, IsTextSelectionEnabled = false };
        t.TextReadingOrder = ui ? TextReadingOrder.UseFlowDirection : TextReadingOrder.DetectFromContent;
        if (!wrap) t.TextTrimming = TextTrimming.CharacterEllipsis;
        if (fg != null) t.Foreground = fg;
        return t;
    }
}

/// <summary>Lays children out left to right and wraps to the next line (chips, toggle groups).</summary>
public sealed class WrapPanel : Panel
{
    public double HorizontalSpacing { get; set; } = 6;
    public double VerticalSpacing { get; set; } = 6;

    protected override Size MeasureOverride(Size available)
    {
        double x = 0, y = 0, line = 0, width = 0;
        foreach (var c in Children)
        {
            c.Measure(new Size(available.Width, double.PositiveInfinity));
            var s = c.DesiredSize;
            if (x > 0 && x + s.Width > available.Width) { y += line + VerticalSpacing; x = 0; line = 0; }
            x += s.Width + HorizontalSpacing;
            line = Math.Max(line, s.Height);
            width = Math.Max(width, x - HorizontalSpacing);
        }
        return new Size(double.IsInfinity(available.Width) ? width : Math.Min(width, available.Width), y + line);
    }

    protected override Size ArrangeOverride(Size final)
    {
        double x = 0, y = 0, line = 0;
        foreach (var c in Children)
        {
            var s = c.DesiredSize;
            if (x > 0 && x + s.Width > final.Width) { y += line + VerticalSpacing; x = 0; line = 0; }
            c.Arrange(new Rect(x, y, s.Width, s.Height));
            x += s.Width + HorizontalSpacing;
            line = Math.Max(line, s.Height);
        }
        return final;
    }
}
