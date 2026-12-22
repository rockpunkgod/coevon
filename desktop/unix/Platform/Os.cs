using System.Diagnostics;
using System.Text.RegularExpressions;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Media.Imaging;
using SkiaSharp;
using System.Runtime.InteropServices.WindowsRuntime;

namespace ArchMap;

/// <summary>What the window asks of macOS or Linux. The Windows version is win/Platform/Os.cs.</summary>
public static partial class Os
{
    static readonly bool Mac = OperatingSystem.IsMacOS();

    public static readonly StringComparison PathComparison = Mac ? StringComparison.OrdinalIgnoreCase : StringComparison.Ordinal;

    public static readonly string[] ProgramTypes = ["*"];
    public const string ProgramExample = "/usr/bin/python3";

    /// <summary>The same folder the host and the command line use (crates/archmap-infra/src/paths.rs).</summary>
    public static string DataFolder
    {
        get
        {
            static string? Set(string name) => Environment.GetEnvironmentVariable(name) is { Length: > 0 } v && Path.IsPathRooted(v) ? v : null;
            if (Set("COEVON_HOME") is { } own) return Path.Combine(own, "state");
            var home = Set("HOME") ?? Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
            return Mac ? Path.Combine(home, "Library", "Application Support", "Coevon")
                : Path.Combine(Set("XDG_STATE_HOME") ?? Path.Combine(home, ".local", "state"), "coevon");
        }
    }

    public static string ProgramFile(string name) => name;

    /// <summary>A program's name without its version: python for python3.12, clang for clang-18.</summary>
    public static string ProgramName(string path) => Version().Replace(Path.GetFileName(path), "");
    [GeneratedRegex(@"-?\d+(\.\d+)*$")] private static partial Regex Version();

    public static bool IsProgram(string path)
    {
        try { return File.Exists(path) && (File.GetUnixFileMode(path) & (UnixFileMode.UserExecute | UnixFileMode.GroupExecute | UnixFileMode.OtherExecute)) != 0; }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { return false; }
    }
    public static readonly string[] ScriptTypes = [];

    public static void Start() { }

    public static void FrameworkLanguage(string code) => Windows.Globalization.ApplicationLanguages.PrimaryLanguageOverride = code;

    /// <summary>AppWindow counts in screen pixels here too.</summary>
    public static double Scale(Window window) => window.Content?.XamlRoot?.RasterizationScale is > 0 and var s ? s : 1;

    /// <summary>The system's window manager places new windows.</summary>
    public static void Center(Microsoft.UI.Windowing.AppWindow window, int width, int height) { }

    /// <summary>Opens a file in VS Code at a line, or with the usual program for it when VS Code is not there.</summary>
    public static void OpenFile(string path, int line)
    {
        const string app = "/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code";
        var code = FindOnPath("code") ?? (Mac && File.Exists(app) ? app : null);
        if (code != null) Run(code, "-g", line > 0 ? $"{path}:{line}" : path);
        else Run(Mac ? "open" : "xdg-open", path);
    }

    /// <summary>
    /// An entrance that begins before its element is on screen never runs here and would leave it invisible. Once its time is
    /// over the element is simply there.
    /// </summary>
    public static void Settle(UIElement element, Microsoft.UI.Composition.Visual visual, int milliseconds)
    {
        var timer = element.DispatcherQueue.CreateTimer();
        timer.Interval = TimeSpan.FromMilliseconds(milliseconds + 50);
        timer.IsRepeating = false;
        timer.Tick += (_, _) =>
        {
            if (visual.Opacity >= 1) return;
            visual.StopAnimation("Opacity");
            visual.StopAnimation("Translation");
            visual.Opacity = 1;
            visual.Properties.InsertVector3("Translation", default);
        };
        timer.Start();
    }

    static string? FindOnPath(string program) =>
        (Environment.GetEnvironmentVariable("PATH") ?? "").Split(':', StringSplitOptions.RemoveEmptyEntries)
            .Where(Path.IsPathRooted).Select(dir => Path.Combine(dir, program)).FirstOrDefault(IsProgram);

    /// <summary>Starts a program without a shell, so a file name is never read as a command.</summary>
    static Process? Run(string program, params string[] args)
    {
        var info = new ProcessStartInfo(program) { UseShellExecute = false };
        foreach (var arg in args) info.ArgumentList.Add(arg);
        return Process.Start(info);
    }

    /// <summary>Shows a file in its folder: Finder selects it, other file managers open the folder.</summary>
    public static void Reveal(string path)
    {
        if (Mac) Run("open", "-R", path);
        else Run("xdg-open", Path.GetDirectoryName(path) ?? path);
    }

    /// <summary>Draws the window's content into a PNG.</summary>
    public static async Task Capture(Window window, string path)
    {
        var picture = new RenderTargetBitmap();
        await picture.RenderAsync(window.Content);
        var pixels = (await picture.GetPixelsAsync()).ToArray();
        using var image = SKImage.FromPixelCopy(new SKImageInfo(picture.PixelWidth, picture.PixelHeight, SKColorType.Bgra8888, SKAlphaType.Premul), pixels);
        using var png = image.Encode(SKEncodedImageFormat.Png, 100);
        await File.WriteAllBytesAsync(path, png.ToArray());
    }

    /// <summary>The desktop file or the app bundle carries the icon.</summary>
    public static void KeepIcon() { }

    /// <summary>The icons of the same design as Windows', at the same code points.</summary>
    public static string IconFont => Path.Combine(AppContext.BaseDirectory, "Uno.Fonts.Fluent", "Fonts", "uno-fluentui-assets.ttf");

    /// <summary>Fonts for the map's text, best first. Scripts a font lacks come from the system.</summary>
    public static readonly string[] TextFonts = Mac ? [".AppleSystemUIFont", "SF Pro Text", "Helvetica Neue"] : ["Inter", "Noto Sans", "Ubuntu", "Cantarell", "DejaVu Sans"];
}
