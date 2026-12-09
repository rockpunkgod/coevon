using ArchMap.Ui;
using System.Runtime.InteropServices;
using Microsoft.UI.Xaml;

namespace ArchMap;

public sealed class LaunchOptions
{
    public string? Map;
    /// <summary>The checkout to use when the map is kept outside it.</summary>
    public string? Repo;
    public string? Select;
    public string? View;
    public string? Trace;
    public bool Agent;
    public string? Shot;
    public int Width = 1440, Height = 900;

    public static LaunchOptions Parse(string[] args)
    {
        var o = new LaunchOptions();
        for (int i = 0; i < args.Length; i++)
        {
            string Next() => i + 1 < args.Length ? args[++i] : "";
            switch (args[i])
            {
                case "--map": o.Map = Next(); break;
                case "--repo": o.Repo = Next(); break;
                case "--select": o.Select = Next(); break;
                case "--view": o.View = Next(); break;
                case "--trace": o.Trace = Next(); break;
                case "--agent": o.Agent = true; break;
                case "--shot": o.Shot = Next(); break;
                case "--size":
                    var parts = Next().Split('x');
                    if (parts.Length == 2 && int.TryParse(parts[0], out var w) && int.TryParse(parts[1], out var h)) (o.Width, o.Height) = (w, h);
                    break;
                default:
                    if (!args[i].StartsWith("--")) o.Map = args[i];
                    break;
            }
        }
        return o;
    }
}

public partial class App : Application
{
    MainWindow? window;

    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    static extern int SetCurrentProcessExplicitAppUserModelID(string appId);

    public App()
    {
        // The interface is Chinese whatever Windows is set to. Otherwise built-in names appear in another language, and one
        // line of text mixes two fonts because shared characters use that language's font.
        Microsoft.Windows.Globalization.ApplicationLanguages.PrimaryLanguageOverride = "zh-CN";
        InitializeComponent();
        try { SetCurrentProcessExplicitAppUserModelID("ArchMap.Desktop"); } catch { }
        // Off unless a path is given. It records exceptions as they are thrown, including the ones that end the process.
        if (Environment.GetEnvironmentVariable("ARCHMAP_TRACE") is { Length: > 0 } trace && Path.IsPathFullyQualified(trace))
            AppDomain.CurrentDomain.FirstChanceException += (_, e) =>
            {
                var text = $"{DateTime.Now:HH:mm:ss.fff} {e.Exception.GetType().Name} 0x{e.Exception.HResult:X8} {e.Exception.Message}\n{Environment.StackTrace}\n\n";
                try { lock (trace) File.AppendAllText(trace, text); }
                catch (IOException) { }
            };
        UnhandledException += (_, e) =>
        {
            e.Handled = true;
            Report(e.Exception);
        };
    }

    /// <summary>
    /// Runs a callback queued from another thread or a timer. WinUI ends the process when one of those throws, without asking
    /// the handler above, so one page that fails to draw would take the window and its running work with it.
    /// </summary>
    public static void Guard(Action act)
    {
        try { act(); }
        catch (Exception e) { Report(e); }
    }

    /// <summary>Reports a problem from inside a drawing callback. The message changes the layout, so it waits until the callback ends.</summary>
    public static void Problem(Exception error)
    {
        if ((Current as App)?.window?.DispatcherQueue.TryEnqueue(() => Report(error)) != true) Report(error);
    }

    static void Report(Exception error)
    {
        try
        {
            Directory.CreateDirectory(Model.Engine.LocalBase);
            File.AppendAllText(Path.Combine(Model.Engine.LocalBase, "app-error.log"), $"{DateTime.Now:yyyy-MM-dd HH:mm:ss} {error}\n\n");
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
        try { (Current as App)?.window?.ShowMessage(Tr.T("app-something-went-wrong-in"), error: true); }
        catch (Exception) { }
    }

    protected override void OnLaunched(LaunchActivatedEventArgs args)
    {
        var options = LaunchOptions.Parse(Environment.GetCommandLineArgs().Skip(1).ToArray());
        window = new MainWindow(options);
        window.Activate();
        // Shortcuts show the icon of the release that runs (after an install or a rollback by any launcher).
        _ = Task.Run(Model.InstallIcon.Keep);
    }
}
