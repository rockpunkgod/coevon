using Microsoft.UI.Xaml;
using Windows.UI;
using Windows.UI.ViewManagement;

namespace ArchMap.Ui;

/// <summary>Fluent colour tokens for custom drawing (Win2D), for the current theme and system accent.</summary>
public sealed class Palette
{
    public bool Dark { get; private set; }
    public Color Text1, Text2, Text3, TextDisabled, OnAccent;
    public Color Card, CardRaised, CardHover, CardStroke, Divider;
    public Color Subtle, SubtleHover, SubtlePressed;
    public Color Accent, AccentText, AccentSoft, AccentFaint;
    public Color Line, LineStrong, Loop, Link, Exit, Ok;
    public Color Shadow, Focus;
    public Color[] Lanes = Array.Empty<Color>();
    public Color[] LaneSoft = Array.Empty<Color>();

    static readonly UISettings Settings = new();

    public static Palette For(ElementTheme theme)
    {
        var p = new Palette();
        p.Refresh(theme);
        return p;
    }

    public void Refresh(ElementTheme theme)
    {
        Dark = theme == ElementTheme.Dark;
        Color accent, accentText;
        try
        {
            accent = Settings.GetColorValue(Dark ? UIColorType.AccentLight2 : UIColorType.AccentDark1);
            accentText = Settings.GetColorValue(Dark ? UIColorType.AccentLight3 : UIColorType.AccentDark2);
        }
        catch
        {
            accent = Dark ? C(0x60, 0xCD, 0xFF) : C(0x00, 0x5F, 0xB8);
            accentText = Dark ? C(0x99, 0xEB, 0xFF) : C(0x00, 0x3E, 0x92);
        }
        Accent = accent;
        AccentText = accentText;
        AccentSoft = A(accent, (byte)(Dark ? 0x40 : 0x30));
        AccentFaint = A(accent, (byte)(Dark ? 0x1C : 0x14));
        if (Dark)
        {
            Text1 = C(0xFF, 0xFF, 0xFF);
            Text2 = A(Text1, 0xC5);
            Text3 = A(Text1, 0x87);
            TextDisabled = A(Text1, 0x5D);
            OnAccent = C(0x00, 0x00, 0x00);
            Card = C(0x2B, 0x2B, 0x2B, 0xF2);
            CardRaised = C(0x32, 0x32, 0x32, 0xF5);
            CardHover = C(0x36, 0x36, 0x36, 0xF5);
            CardStroke = A(C(0xFF, 0xFF, 0xFF), 0x14);
            Divider = A(C(0xFF, 0xFF, 0xFF), 0x15);
            Subtle = A(C(0xFF, 0xFF, 0xFF), 0x06);
            SubtleHover = A(C(0xFF, 0xFF, 0xFF), 0x0F);
            SubtlePressed = A(C(0xFF, 0xFF, 0xFF), 0x0A);
            Line = A(C(0xFF, 0xFF, 0xFF), 0x4A);
            LineStrong = A(C(0xFF, 0xFF, 0xFF), 0x9A);
            Loop = C(0xF7, 0xA8, 0x5C);
            Link = C(0xB9, 0x9C, 0xF8);
            Exit = C(0xFF, 0x99, 0xA4);
            Ok = C(0x6C, 0xCB, 0x5F);
            Shadow = A(C(0, 0, 0), 0x50);
            Focus = C(0xFF, 0xFF, 0xFF);
            Lanes = new[] { C(0x60, 0xCD, 0xFF), C(0xB9, 0x9C, 0xF8), C(0x5E, 0xD6, 0xB4), C(0xF7, 0xA8, 0x5C), C(0xF2, 0x8C, 0xB5), C(0xA9, 0xD9, 0x6C) };
        }
        else
        {
            Text1 = A(C(0, 0, 0), 0xE4);
            Text2 = A(C(0, 0, 0), 0x9E);
            Text3 = A(C(0, 0, 0), 0x72);
            TextDisabled = A(C(0, 0, 0), 0x5C);
            OnAccent = C(0xFF, 0xFF, 0xFF);
            Card = C(0xFF, 0xFF, 0xFF, 0xF2);
            CardRaised = C(0xFF, 0xFF, 0xFF);
            CardHover = C(0xF9, 0xF9, 0xF9);
            CardStroke = A(C(0, 0, 0), 0x14);
            Divider = A(C(0, 0, 0), 0x0F);
            Subtle = A(C(0, 0, 0), 0x04);
            SubtleHover = A(C(0, 0, 0), 0x09);
            SubtlePressed = A(C(0, 0, 0), 0x06);
            Line = A(C(0, 0, 0), 0x40);
            LineStrong = A(C(0, 0, 0), 0x90);
            Loop = C(0xC2, 0x5E, 0x00);
            Link = C(0x6B, 0x45, 0xC9);
            Exit = C(0xC4, 0x2B, 0x1C);
            Ok = C(0x0F, 0x7B, 0x0F);
            Shadow = A(C(0, 0, 0), 0x22);
            Focus = C(0, 0, 0);
            Lanes = new[] { C(0x00, 0x67, 0xC0), C(0x7A, 0x4F, 0xD1), C(0x0B, 0x7A, 0x63), C(0xBC, 0x5A, 0x00), C(0xB4, 0x23, 0x6A), C(0x4A, 0x7C, 0x1C) };
        }
        LaneSoft = Lanes.Select(l => A(l, (byte)(Dark ? 0x30 : 0x1E))).ToArray();
    }

    public Color LaneColor(int slot) => Lanes[((slot % Lanes.Length) + Lanes.Length) % Lanes.Length];
    public Color LaneSoftColor(int slot) => LaneSoft[((slot % LaneSoft.Length) + LaneSoft.Length) % LaneSoft.Length];

    /// <summary>Colour of a relation kind (step ↔ module): data in, data out, configuration, plain use.</summary>
    public Color HowColor(string how) => how switch
    {
        "收" or "读" or "中断" => Dark ? C(0x5E, 0xD6, 0xB4) : C(0x0B, 0x7A, 0x63),
        "写" => Dark ? C(0xF7, 0xA8, 0x5C) : C(0xBC, 0x5A, 0x00),
        "配置" => Text3,
        _ => Dark ? C(0x9A, 0xC8, 0xFF) : C(0x2B, 0x5C, 0xA8),
    };

    public static Color C(byte r, byte g, byte b, byte a = 0xFF) => Color.FromArgb(a, r, g, b);
    public static Color A(Color c, byte a) => Color.FromArgb(a, c.R, c.G, c.B);
    public static Color Fade(Color c, float k) => Color.FromArgb((byte)Math.Clamp(c.A * k, 0, 255), c.R, c.G, c.B);

    public static Color Mix(Color a, Color b, float t)
    {
        t = Math.Clamp(t, 0, 1);
        return Color.FromArgb((byte)(a.A + (b.A - a.A) * t), (byte)(a.R + (b.R - a.R) * t), (byte)(a.G + (b.G - a.G) * t), (byte)(a.B + (b.B - a.B) * t));
    }
}

/// <summary>Fluent motion: curves and durations from the Windows design guidance.</summary>
public static class Motion
{
    public const double Fast = 0.083, Normal = 0.167, Slow = 0.25, Page = 0.30;

    static readonly UISettings Settings = new();

    /// <summary>"on" or "reduced" is the user's choice for this program. Anything else follows Windows.</summary>
    public static string Choice { get; set; } = "";

    public static bool Enabled
    {
        get
        {
            if (Choice is "on" or "reduced") return Choice == "on";
            try { return Settings.AnimationsEnabled; } catch { return true; }
        }
    }

    /// <summary>Decelerate (0, 0, 0, 1): things arriving.</summary>
    public static double Decelerate(double t) => Bezier(t, 0.0, 0.0, 0.0, 1.0);

    /// <summary>Point to point (0.55, 0.55, 0, 1): things moving on screen.</summary>
    public static double PointToPoint(double t) => Bezier(t, 0.55, 0.55, 0.0, 1.0);

    static double Bezier(double t, double x1, double y1, double x2, double y2)
    {
        t = Math.Clamp(t, 0, 1);
        double lo = 0, hi = 1, u = t;
        for (int i = 0; i < 24; i++)
        {
            u = (lo + hi) / 2;
            double x = 3 * (1 - u) * (1 - u) * u * x1 + 3 * (1 - u) * u * u * x2 + u * u * u;
            if (x < t) lo = u; else hi = u;
        }
        return 3 * (1 - u) * (1 - u) * u * y1 + 3 * (1 - u) * u * u * y2 + u * u * u;
    }
}
