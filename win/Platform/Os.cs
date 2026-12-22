using System.Diagnostics;
using System.Runtime.InteropServices;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Windows.Graphics;
using WinRT.Interop;

namespace ArchMap;

/// <summary>
/// What the window asks of Windows itself. The macOS and Linux apps compile the rest of this folder unchanged and bring
/// their own version of this class (desktop/unix/Platform/Os.cs), so anything that differs between systems belongs here.
/// </summary>
public static class Os
{
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("shell32.dll", CharSet = CharSet.Unicode)] static extern int SetCurrentProcessExplicitAppUserModelID(string appId);

    public const StringComparison PathComparison = StringComparison.OrdinalIgnoreCase;

    /// <summary>What the picker offers when the person chooses a program such as Python.</summary>
    public static readonly string[] ProgramTypes = [".exe"];
    public const string ProgramExample = @"C:\…\python.exe";

    /// <summary>The folder Coevon keeps this person's data in.</summary>
    public static string DataFolder => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "ArchMap-v31");

    /// <summary>The file name of a program, such as coevon.exe for coevon.</summary>
    public static string ProgramFile(string name) => IsProgram(name) ? name : name + ".exe";
    /// <summary>A program's name without what this system adds to it.</summary>
    public static string ProgramName(string path) => Path.GetFileNameWithoutExtension(path);

    /// <summary>Whether the host can run this file. It runs only .exe files, never a .cmd or .bat script.</summary>
    public static bool IsProgram(string path) => path.EndsWith(".exe", StringComparison.OrdinalIgnoreCase);
    public static readonly string[] ScriptTypes = [".cmd", ".bat", ".ps1"];

    public static void Start()
    {
        try { SetCurrentProcessExplicitAppUserModelID("Coevon.Desktop"); } catch { }
    }

    /// <summary>The language of the words the framework itself shows.</summary>
    public static void FrameworkLanguage(string code) => Microsoft.Windows.Globalization.ApplicationLanguages.PrimaryLanguageOverride = code;

    /// <summary>Screen pixels per layout pixel. AppWindow counts in screen pixels.</summary>
    public static double Scale(Window window) => GetDpiForWindow(WindowNative.GetWindowHandle(window)) / 96.0;

    public static void Center(AppWindow window, int width, int height)
    {
        var area = DisplayArea.GetFromWindowId(window.Id, DisplayAreaFallback.Primary).WorkArea;
        window.Move(new PointInt32(area.X + Math.Max(0, (area.Width - width) / 2), area.Y + Math.Max(0, (area.Height - height) / 2)));
    }

    /// <summary>Opens a file in VS Code at a line, or with Windows when VS Code is not there.</summary>
    public static void OpenFile(string path, int line)
    {
        var code = FindOnPath("code.cmd");
        if (code != null)
            Process.Start(new ProcessStartInfo("cmd.exe", $"/c \"\"{code}\" -g \"{path}{(line > 0 ? ":" + line : "")}\"\"") { CreateNoWindow = true, UseShellExecute = false });
        else Process.Start(new ProcessStartInfo(path) { UseShellExecute = true });
    }

    /// <summary>Windows always finishes an entrance, also of an element that was not on screen yet when it began.</summary>
    public static void Settle(UIElement element, Microsoft.UI.Composition.Visual visual, int milliseconds) { }

    static string? FindOnPath(string exe) =>
        (Environment.GetEnvironmentVariable("PATH") ?? "").Split(';', StringSplitOptions.RemoveEmptyEntries)
            .Select(dir => { try { return Path.Combine(dir.Trim(), exe); } catch { return ""; } })
            .FirstOrDefault(File.Exists);

    /// <summary>Shows a file in its folder.</summary>
    public static void Reveal(string path) =>
        Process.Start(new ProcessStartInfo("explorer.exe", $"/select,\"{path}\"") { UseShellExecute = false });

    public static Task Capture(Window window, string path)
    {
        Shot.Capture(WindowNative.GetWindowHandle(window), path);
        return Task.CompletedTask;
    }

    /// <summary>Shortcuts show the icon of the release that runs (after an install or a rollback by any launcher).</summary>
    public static void KeepIcon() => InstallIcon.Keep();
}
