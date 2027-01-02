using System.Diagnostics;
using System.Numerics;
using System.Runtime.InteropServices;
using System.Text.Json;
using ArchMap.Model;
using ArchMap.Ui;
using ArchMap.Views;
using Microsoft.UI;
using Microsoft.UI.Composition;
using Microsoft.UI.Input;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Hosting;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Media.Imaging;
using Windows.ApplicationModel.DataTransfer;
using Windows.Foundation;
using Windows.Graphics;
using Windows.Storage.Pickers;
using Windows.System;
using WinRT.Interop;

namespace ArchMap;

public sealed partial class MainWindow : Window, IShell
{
    public static (string Keys, string What)[] KeyList => new[]
    {
        ("Ctrl+F", Tr.T("main-search")), ("Esc", Tr.T("main-clear-search-trace-selection")), ("Ctrl+1 … 6", Tr.T("main-map-flow-interfaces-do")), ("Ctrl+Shift+1 … 9", Tr.T("main-repo-group-s-repositories")), ("Ctrl+Shift+F", Tr.T("main-find-in-repo-group")), ("Alt+← / Alt+→", Tr.T("main-back-previous-or-next")), ("↑ ↓ ← →", Tr.T("main-move-between-steps")),
        ("Alt+1 … 6", Tr.T("main-open-or-close-current")), ("Ctrl+N", Tr.T("title-business")),
        (Tr.T("main-shift-arrow-keys-shift"), Tr.T("main-select-run-flow")), (Tr.T("main-ctrl-click-ctrl-space"), Tr.T("main-add-selection-one-at")), ("Ctrl+A", Tr.T("main-select-whole-stage")), ("D / U", Tr.T("main-trace-downstream-upstream")),
        ("Ctrl+C", Tr.T("details-copy-change-order")), ("Ctrl+Enter", Tr.T("main-add-do-list-in")), ("Ctrl+Shift+C", Tr.T("main-copy-ticked-do-items")), ("Ctrl+I", Tr.T("main-show-or-hide-right")),
        ("Ctrl+O", Tr.T("main-open-another-map")), ("F5", Tr.T("main-read-map-again")), ("F6", Tr.T("main-move-between-search-content")), (Tr.T("main-shift-f10-menu-key"), Tr.T("main-context-menu")),
        (Tr.T("main-map-drag-wheel"), Tr.T("main-pan-shift-wheel-sideways")), (Tr.T("main-map-ctrl-wheel-0"), Tr.T("main-zoom-fit-window")), (Tr.T("main-map-double-click-empty"), Tr.T("main-fit-window")),
    };

    readonly LaunchOptions options;
    readonly GraphView graph;
    readonly GuideView guide;
    readonly FlowView flow;
    readonly ModulesView modules;
    readonly DetailsPane details;
    string? newModuleId;
    readonly Dictionary<string, FrameworkElement> pages = new();
    readonly DispatcherQueueTimerWrapper reloadTimer, saveTimer, infoTimer, activityTimer;
    CancellationTokenSource? loading;
    string? mapPath, repoPath;
    bool firstLoad = true, navSync;
    readonly SemaphoreSlim mapSwitch = new(1, 1);
    string view = "graph";

    public MapData? Data { get; private set; }
    public AppState State { get; private set; } = new();
    List<string> sel = new();
    public IReadOnlyList<string> Sel => sel;
    public HashSet<string> SelSet { get; private set; } = new();
    public string? FocusId { get; private set; }
    string? anchor;
    public string? TraceDir { get; private set; }
    public Dictionary<string, int> Traced { get; private set; } = new();
    public HashSet<string>? Matches { get; private set; }
    public HashSet<string>? Highlight { get; private set; }

    public MainWindow(LaunchOptions options)
    {
        this.options = options;
        InitializeComponent();
        // The native title bar is valid before the first XAML layout, even
        // if the user minimizes the window immediately after activation.
        AppWindow.Changed += OnCaptionWindowChanged;
        SystemBackdrop = new MicaBackdrop { Kind = Microsoft.UI.Composition.SystemBackdrops.MicaKind.Base };
        var ico = Path.Combine(AppContext.BaseDirectory, "Assets", "archmap.ico");
        if (File.Exists(ico)) AppWindow.SetIcon(ico);
        var png = Path.Combine(AppContext.BaseDirectory, "Assets", "archmap.png");
        if (File.Exists(png)) TitleIcon.Source = new BitmapImage(new Uri(png));
        PlaceWindow();

        Host = new HostClient(DispatcherQueue);
        graph = new GraphView(this);
        guide = new GuideView(this);
        guide.ClearSearch += () => Search.Text = "";
        flow = new FlowView(this);
        modules = new ModulesView(this);
        todo = new TodoPage(this);
        tasks = new TasksPage(this);
        var checkOnOpen = options.View == "diagnose";
        void OpenCheckWhenReady()
        {
            // Small maps can finish before the window has a XamlRoot.
            // Either event may arrive first. Consume the launch request once.
            if (!checkOnOpen || !Root.IsLoaded || Root.XamlRoot == null || Data?.Features == null) return;
            checkOnOpen = false;
            if (view == "guide") _ = guide.ShowDiagnostics();
        }
        guide.FeaturesReady += () =>
        {
            if (view == "tasks") tasks.Refresh();
            OpenCheckWhenReady();
        };
        team = new TeamPage(this);
        changes = new ChangesPage(this);
        details = new DetailsPane(this);
        chat = new ChatPane(this) { Visibility = Visibility.Collapsed };
        strip = new ActivityStrip(this);
        selection = new SelectionBar(this, PageHost);
        StripHost.Child = strip;
        SelectionHost.Child = selection;
        pages["graph"] = graph;
        pages["guide"] = guide;
        pages["flow"] = flow;
        pages["modules"] = modules;
        pages["todo"] = todo;
        pages["tasks"] = tasks;
        pages["team"] = team;
        pages["changes"] = changes;
        foreach (var p in pages.Values) { p.Visibility = Visibility.Collapsed; PageHost.Children.Add(p); }
        graph.Margin = new Thickness(8, 0, 0, 0);
        InitDrill();
        InitDraft();
        InitMapUpdate();
        InitRepoGroup();
        PaneBody.Children.Add(details);
        PaneBody.Children.Add(chat);
        Splitter.Moved += OnSplitter;
        graph.ZoomChanged += z =>
        {
            var text = ZoomLabel(z);
            if (ZoomText.Content as string == text) return;
            ZoomText.Content = text;
            AutomationProperties.SetName(ZoomText, Tr.T("main-zoom-fit-window-2", ("text", text)));
        };

        var q = DispatcherQueue;
        reloadTimer = new(q, TimeSpan.FromMilliseconds(450), () => _ = Reload(external: true));
        saveTimer = new(q, TimeSpan.FromMilliseconds(800), SaveState);
        infoTimer = new(q, TimeSpan.FromMilliseconds(3200), () => Info.IsOpen = false);
        activityTimer = new(q, TimeSpan.FromMilliseconds(350), () => _ = ReadActivity());
        Root.PreviewKeyDown += OnPreviewKeyDown;
        Root.ActualThemeChanged += (_, _) => { graph.Refresh(); details.Rebuild(); };
        Closed += (_, _) =>
        {
            AppTitleBar.LayoutUpdated -= UpdateCaptionInput;
            AppWindow.Changed -= OnCaptionWindowChanged;
            captionInput = null;
            captionToggle = null;
            reloadTimer.Stop();
            loading?.Cancel();
            guide.ClearProject();
            overlayRead?.Cancel();
            activityWatch?.Dispose();
            saveTimer.Stop();
            if (!closeConfirmed) { chat.SaveDraft(); StoreState(); }
            SaveWindow();
            Host.Dispose();
        };
        Info.Closed += (_, _) => infoTimer.Stop();
        ProjectMenu.Opening += (_, _) => FillRecent();
        WireHost();
        SetUpNotifications();
        RequirementMarks();

        Search.Loaded += (_, _) =>
        {
            if (FindPart<Grid>(AppTitleBar, "PART_ContentPresenterGrid") is { } slot)
            {
                slot.SizeChanged += (_, _) => FitSearch();
                searchSlot = slot;
            }
            FitSearch();
        };
        Search.SizeChanged += (_, _) => FitSearch();
        MapHeader.SizeChanged += (_, _) => FitHeader();
        selection.SizeChanged += (_, _) => FitSelectionSpace();
        Root.Loaded += (_, _) =>
        {
            RequestCaption();
            Root.XamlRoot.Changed += (_, _) => FitCaptionGap();
            OpenCheckWhenReady();
        };
        graph.LegendHeightChanged += FitSelectionSpace;
        decisionsFlyout.Opening += (_, _) => FitDecisions();
        var presenter = new Style(typeof(FlyoutPresenter)) { BasedOn = Res.Style("DefaultFlyoutPresenterStyle") };
        presenter.Setters.Add(new Setter(FrameworkElement.MaxHeightProperty, double.PositiveInfinity));
        presenter.Setters.Add(new Setter(ScrollViewer.VerticalScrollBarVisibilityProperty, ScrollBarVisibility.Disabled));
        decisionsFlyout.FlyoutPresenterStyle = presenter;
        InitLanguage();
        LayoutProbe.Start(Root, Environment.GetEnvironmentVariable("ARCHMAP_LAYOUT_PROBE"));
        SetTheme(Environment.GetEnvironmentVariable("ARCHMAP_THEME") ?? savedTheme);
        (Motion.Choice switch { "on" => MotionOn, "reduced" => MotionReduced, _ => MotionSystem }).IsChecked = true;
        SetView(checkOnOpen ? "guide" : options.View ?? "guide", animate: false);
        PaneTabs.SelectedItem = options.Agent ? ChatTab : DetailsTab;
        if (options.Map != null) _ = OpenMap(options.Map, options.Repo);
        else _ = OpenLast();
    }

    static string ZoomLabel(double zoom)
    {
        var space = Tr.Current switch { "fr" => "\u202F", "ru" or "es" => "\u00A0", _ => "" };
        return Math.Round(zoom * 100).ToString("0", Tr.Culture) + space + Tr.PlainDisplay(Tr.Culture.NumberFormat.PercentSymbol);
    }

    // ------------------------------------------------------------------ window placement

    bool captionReady, captionQueued;
    InputNonClientPointerSource? captionInput;
    Button? captionToggle;
    RectInt32[]? captionRegions;
    bool inputUpdateQueued;

    bool CaptionIsMinimized => AppWindow.Presenter is OverlappedPresenter { State: OverlappedPresenterState.Minimized }
        || IsIconic(WindowNative.GetWindowHandle(this));

    void OnCaptionWindowChanged(AppWindow sender, AppWindowChangedEventArgs args)
    {
        if (!captionReady) RequestCaption();
        else if (args.DidSizeChange || args.DidPresenterChange) DispatcherQueue.TryEnqueue(FitCaptionGap);
    }

    void RequestCaption()
    {
        if (captionReady || captionQueued || !Root.IsLoaded) return;
        // Extending content into a minimized non-client area during the
        // initial layout can terminate WinUI with E_INVALIDARG. Run after
        // layout, check again on restoration and install the bar only once.
        captionQueued = DispatcherQueue.TryEnqueue(() => App.Guard(() =>
        {
            captionQueued = false;
            if (!Root.IsLoaded || closeConfirmed || CaptionIsMinimized) return;
            captionReady = true;
            ExtendsContentIntoTitleBar = true;
            SetTitleBar(AppTitleBar);
            AppWindow.TitleBar.PreferredHeightOption = TitleBarHeightOption.Tall;
            FitCaptionGap();
            captionInput = InputNonClientPointerSource.GetForWindowId(AppWindow.Id);
            AppTitleBar.LayoutUpdated += UpdateCaptionInput;
            QueueCaptionInput();
        }));
    }

    void FitCaptionGap()
    {
        if (!captionReady || closeConfirmed || CaptionIsMinimized || AppTitleBar.XamlRoot is not { } xamlRoot
            || FindPart<Grid>(AppTitleBar, "PART_LayoutRoot") is not { } layout
            || layout.FindName("LeftPaddingColumn") is not ColumnDefinition leftColumn
            || layout.FindName("RightPaddingColumn") is not ColumnDefinition rightColumn) return;

        // WinUI can measure its template before the custom title bar is installed and cache zero insets.
        // Update its existing columns in XAML units, swapping their logical order when the layout is mirrored.
        var titleBar = AppWindow.TitleBar;
        double left = titleBar.LeftInset / xamlRoot.RasterizationScale;
        double right = titleBar.RightInset / xamlRoot.RasterizationScale;
        if (AppTitleBar.FlowDirection == FlowDirection.RightToLeft) (left, right) = (right, left);
        if (leftColumn.Width.Value != left) leftColumn.Width = new GridLength(left);
        if (rightColumn.Width.Value != right) rightColumn.Width = new GridLength(right);
    }

    void UpdateCaptionInput(object? sender, object args) => QueueCaptionInput();

    void QueueCaptionInput()
    {
        if (inputUpdateQueued || captionInput is null || closeConfirmed) return;
        inputUpdateQueued = DispatcherQueue.TryEnqueue(ApplyCaptionInput);
    }

    void ApplyCaptionInput()
    {
        inputUpdateQueued = false;
        if (captionInput is not { } input || closeConfirmed || CaptionIsMinimized
            || AppTitleBar.XamlRoot is not { } xamlRoot) return;

        // Header buttons can move without changing the title bar's size. Keep the client input regions
        // aligned with the finished layout, and leave the native caption buttons and drag space to Windows.
        var titleBar = AppWindow.TitleBar;
        int right = AppWindow.ClientSize.Width - titleBar.RightInset;
        double scale = xamlRoot.RasterizationScale;
        if (captionToggle is not { IsLoaded: true })
            captionToggle = FindPart<Button>(AppTitleBar, "PART_PaneToggleButton");
        FrameworkElement?[] controls =
            [captionToggle, ProjectBtn, Search, AppTitleBar.RightHeader as FrameworkElement];
        var regions = new List<RectInt32>(controls.Length);
        foreach (var control in controls)
        {
            if (control is not { Visibility: Visibility.Visible, ActualWidth: > 0, ActualHeight: > 0 }) continue;
            var bounds = control.TransformToVisual(null).TransformBounds(new Rect(0, 0, control.ActualWidth, control.ActualHeight));
            int x = Math.Max(titleBar.LeftInset, (int)Math.Round(bounds.Left * scale));
            int y = (int)Math.Round(bounds.Top * scale);
            int width = Math.Min(right, (int)Math.Round(bounds.Right * scale)) - x;
            int height = (int)Math.Round(bounds.Bottom * scale) - y;
            if (width > 0 && height > 0) regions.Add(new RectInt32(x, y, width, height));
        }
        if (captionRegions != null && captionRegions.SequenceEqual(regions)) return;
        var next = regions.ToArray();
        input.SetRegionRects(NonClientRegionKind.Passthrough, next);
        captionRegions = next;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct Placement
    {
        public uint Length, Flags, Show;
        public int MinX, MinY, MaxX, MaxY, Left, Top, Right, Bottom;
    }

    [DllImport("user32.dll")] static extern bool GetWindowPlacement(IntPtr hwnd, ref Placement placement);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr hwnd);

    double Scale
    {
        get
        {
            var dpi = GetDpiForWindow(WindowNative.GetWindowHandle(this));
            return dpi == 0 ? 1 : dpi / 96.0;
        }
    }

    const int MinimumWidth = 760, MinimumHeight = 520;
    int normalWidth, normalHeight;
    bool restoreMaximized;

    static string WindowFile => Path.Combine(Engine.LocalBase, "window.json");

    /// <summary>The person's language from last time (or Windows'), and a test's or a screenshot's, which doesn't change
    /// the person's choice.</summary>
    internal static void EarlyLanguage()
    {
        var choice = "";
        try
        {
            using var doc = JsonDocument.Parse(File.ReadAllText(WindowFile));
            if (doc.RootElement.ValueKind == JsonValueKind.Object &&
                doc.RootElement.TryGetProperty("language", out var language) && language.ValueKind == JsonValueKind.String)
                choice = language.GetString() ?? "";
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or JsonException) { }
        Tr.Choose(choice);
        var asked = Environment.GetEnvironmentVariable("ARCHMAP_LANGUAGE");
        if (!string.IsNullOrEmpty(asked)) Tr.Set(asked);
        Tr.ApplyFrameworkLanguage();
    }

    void PlaceWindow()
    {
        int w = options.Width, h = options.Height;
        bool maximized = false;
        if (options.Shot == null)
        {
            try
            {
                using var doc = JsonDocument.Parse(File.ReadAllText(WindowFile));
                // AppState writes snake_case. Also accept the camelCase used by other clients.
                if ((doc.RootElement.TryGetProperty("map_language", out var mapLang) ||
                     doc.RootElement.TryGetProperty("mapLanguage", out mapLang)) &&
                    mapLang.ValueKind == JsonValueKind.String && mapLang.GetString() is { } code &&
                    Tr.Languages.Any(language => language.Code == code)) mapLanguage = code;
                w = doc.RootElement.GetProperty("w").GetInt32();
                h = doc.RootElement.GetProperty("h").GetInt32();
                maximized = doc.RootElement.GetProperty("max").GetBoolean();
                if (doc.RootElement.TryGetProperty("theme", out var theme)) savedTheme = theme.GetString() ?? "";
                if (doc.RootElement.TryGetProperty("motion", out var motion)) Motion.Choice = motion.GetString() ?? "";
                if (doc.RootElement.TryGetProperty("requirements", out var marks)) requirementMarks = marks.GetBoolean();
                if (doc.RootElement.TryGetProperty("assembly", out var target) && target.ValueKind == JsonValueKind.String) assemblyTarget = target.GetString();
            }
            catch { }
        }
        var s = Scale;
        var area = DisplayArea.GetFromWindowId(AppWindow.Id, DisplayAreaFallback.Primary).WorkArea;
        // Older builds sometimes saved the dimensions of a minimized icon.
        // Also fit a saved window that used to live on a larger display.
        if (options.Shot == null)
        {
            w = Math.Clamp(w >= MinimumWidth ? w : options.Width, MinimumWidth, Math.Max(MinimumWidth, (int)(area.Width / s)));
            h = Math.Clamp(h >= MinimumHeight ? h : options.Height, MinimumHeight, Math.Max(MinimumHeight, (int)(area.Height / s)));
        }
        normalWidth = w;
        normalHeight = h;
        restoreMaximized = maximized;
        var width = (int)(w * s);
        var height = (int)(h * s);
        AppWindow.Resize(new SizeInt32(width, height));
        AppWindow.Move(new PointInt32(area.X + Math.Max(0, (area.Width - width) / 2), area.Y + Math.Max(0, (area.Height - height) / 2)));
        if (AppWindow.Presenter is OverlappedPresenter op)
        {
            op.PreferredMinimumWidth = (int)(MinimumWidth * s);
            op.PreferredMinimumHeight = (int)(MinimumHeight * s);
            if (maximized) op.Maximize();
        }
    }

    string savedTheme = "";

    /// <summary>The window buttons belong to Windows and need telling, or they vanish against a different theme.</summary>
    void SetTheme(string theme)
    {
        Root.RequestedTheme = theme switch { "light" => ElementTheme.Light, "dark" => ElementTheme.Dark, _ => ElementTheme.Default };
        AppWindow.TitleBar.PreferredTheme = theme switch { "light" => TitleBarTheme.Light, "dark" => TitleBarTheme.Dark, _ => TitleBarTheme.UseDefaultAppMode };
        (theme switch { "light" => ThemeLight, "dark" => ThemeDark, _ => ThemeSystem }).IsChecked = true;
    }

    void OnTheme(object sender, RoutedEventArgs e)
    {
        savedTheme = ReferenceEquals(sender, ThemeLight) ? "light" : ReferenceEquals(sender, ThemeDark) ? "dark" : "";
        SetTheme(savedTheme);
        SaveWindow();
    }

    void OnMotion(object sender, RoutedEventArgs e)
    {
        Motion.Choice = ReferenceEquals(sender, MotionOn) ? "on" : ReferenceEquals(sender, MotionReduced) ? "reduced" : "";
        graph.RestartHalo();
        SaveWindow();
    }

    /// <summary>Whether steps show the state of their requirements. On unless the person turned it off.</summary>
    bool requirementMarks = true;

    void OnRequirementMarks(object sender, RoutedEventArgs e)
    {
        requirementMarks = RequirementsBtn.IsChecked == true;
        RequirementMarks();
        SaveWindow();
    }

    /// <summary>Draws the requirement states again: they changed, or were turned on or off.</summary>
    void RequirementMarks()
    {
        RequirementsBtn.IsChecked = requirementMarks;
        graph.ShowRequirements = requirementMarks;
        graph.Refresh();
        flow.ShowRequirements(requirementMarks ? Host.Get<RequirementsState>("requirements") : null);
    }

    void SaveWindow()
    {
        if (options.Shot != null) return;
        try
        {
            var placement = new Placement { Length = (uint)Marshal.SizeOf<Placement>() };
            if (GetWindowPlacement(WindowNative.GetWindowHandle(this), ref placement))
            {
                var s = Scale;
                int w = (int)Math.Round((placement.Right - placement.Left) / s);
                int h = (int)Math.Round((placement.Bottom - placement.Top) / s);
                if (w >= MinimumWidth && h >= MinimumHeight) (normalWidth, normalHeight) = (w, h);
                const uint maximized = 3, restoreToMaximized = 2;
                restoreMaximized = placement.Show == maximized || (placement.Flags & restoreToMaximized) != 0;
            }
            AppState.WriteFile(WindowFile, new
            {
                w = normalWidth, h = normalHeight, max = restoreMaximized,
                theme = savedTheme, motion = Motion.Choice, requirements = requirementMarks,
                assembly = assemblyTarget, language = Tr.Choice, mapLanguage
            });
        }
        catch { }
    }

    // ------------------------------------------------------------------ loading

    public async Task OpenMap(string path, string? repo = null, bool openedInHost = false)
    {
        await mapSwitch.WaitAsync();
        try
        {
            if (closeConfirmed) return;
            chat.IsEnabled = details.IsEnabled = todo.IsEnabled = false;
            await OpenMapCore(path, repo, openedInHost);
        }
        finally
        {
            chat.IsEnabled = details.IsEnabled = todo.IsEnabled = true;
            mapSwitch.Release();
        }
    }

    async Task OpenMapCore(string path, string? repo, bool openedInHost)
    {
        var p = path;
        if (Directory.Exists(p)) p = Path.Combine(p, "docs", "arch-map.json");
        p = Path.GetFullPath(p);
        var nextRepo = string.IsNullOrWhiteSpace(repo) ? null : Path.GetFullPath(repo);
        if (mapPath != null)
        {
            if (StoreState() is { } problem && !await DiscardState(problem))
            {
                if (openedInHost) await OpenInHost(mapPath);
                return;
            }
            if (!openedInHost)
            {
                if (!Host.Connected && (chat.PendingDraft || todo.PendingEdits)
                    && !await DiscardState(Tr.T("host-background-service-isn-t-2"))) return;
                // The host can refuse a switch when an earlier draft cannot
                // be saved. Keep the current map, selection and history until
                // it has accepted this particular project.
                if (Host.Connected)
                {
                    if (!await todo.SaveEditsAsync() || !await chat.SaveNowAsync(flush: false)
                        || !await SelectProject(p, nextRepo)) return;
                    chat.AcceptProject();
                    openedInHost = true;
                }
            }
        }
        overlayRead?.Cancel();
        lastActivity = null;
        newModuleId = null;
        mapPath = p;
        repoPath = nextRepo;
        if (!walkingTrail) Trail(p, repoPath);
        Data = null;
        guide.ClearProject();
        saveTimer.Stop();
        todo.DiscardEdits();
        State = new();
        sel = new(); SelSet = new(); TraceDir = null; Traced = new(); FocusId = null; anchor = null;
        firstLoad = true;
        var load = Reload(external: false);
        if (Host.Connected && openedInHost)
        {
            hostRevision = Host.Get<ProjectState>("project")?.Revision;
            await ReadRecent();
        }
        else if (Host.Connected) await OpenInHost(p);
        else await Connect();
        await load;
        // The file changed meanwhile, so it is being read once more and that reading opens it.
        while (Loading.IsActive && Data == null && mapPath == p) await Task.Delay(50);
        // A restored view may have appeared before either half of the project was ready.
        if (view == "tasks" && mapPath == p && Data != null) await tasks.OpenedAsync();
    }

    async Task Reload(bool external)
    {
        if (mapPath == null) return;
        loading?.Cancel();
        var cts = loading = new CancellationTokenSource();
        Loading.IsActive = Data == null;
        ShowEmpty(false);
        MapData d;
        try
        {
            var (path, repo) = (mapPath, repoPath);
            d = await Task.Run(() => Engine.LoadAsync(path, cts.Token, repo));
        }
        catch (OperationCanceledException) { return; }
        catch (Exception e)
        {
            Loading.IsActive = false;
            if (Data == null && options.Shot is { } shot)
            {
                Shot.Fail(shot, e);
                Close();
                return;
            }
            if (Data == null) ShowEmpty(true, e.Message);
            else ShowMessage(Tr.T("main-reading-again-failed-so", ("message", e.Message)), error: true);
            return;
        }
        if (cts.IsCancellationRequested) return;
        Loading.IsActive = false;
        if (Data is { } current && (current.StateKey != d.StateKey || !SamePath(current.Repo, d.Repo)
            || !SamePath(current.DiskPath("."), d.DiskPath("."))))
        {
            ShowMessage(Tr.T("map-watch-outside-change-switched-map"), error: true);
            return;
        }
        Apply(d, external);
    }

    void Apply(MapData d, bool external)
    {
        var first = firstLoad;
        if (first)
        {
            State = AppState.Load(d.StateKey);
            if (options.View == null) SetView(options.Select != null || options.Trace != null ? "graph" : State.View, animate: false);
            graph.AllEdges = State.AllEdges;
            AllEdgesBtn.IsChecked = State.AllEdges;
            if (options.Agent) State.Details = true;
            LayoutPane();
        }
        firstLoad = false;
        // The place given on the command line is for the first map. A map opened later in this window has its own saved place.
        var (select, trace) = (options.Select, options.Trace);
        options.Select = options.Trace = null;
        Data = d;
        d.SetDisplayRoles(Host.Get<ProjectState>("project"));
        lastActivity = null;
        WatchActivity();
        activityTimer.Restart();
        // Step names in 待你决定 come from this map.
        ShowDecisions();
        tasks.Refresh();
        ShowProject(d.Project);
        var keep = (first ? State.Sel : sel).Where(d.Has).ToList();
        if (first && select != null) keep = Expand(d, select);
        if (first && keep.Count == 0)
        {
            var start = d.Doc.Start != null && d.Has(d.Doc.Start) ? d.Doc.Start : d.MainNodes.FirstOrDefault()?.Id ?? d.Nodes.FirstOrDefault()?.Id;
            if (start != null) keep.Add(start);
        }
        if (first && trace is "down" or "up") TraceDir = trace;
        graph.SetData(d, keepView: !first);
        guide.SetProject(d);
        if (view == "tasks") guide.Open();
        flow.SetData(d);
        modules.SetData(d);
        // The flow list was rebuilt; its rows take the requirement states again.
        RequirementMarks();
        sel = d.SortIds(keep);
        State.Sel = sel;
        SelSet = new(sel);
        anchor = sel.FirstOrDefault();
        FocusId = sel.FirstOrDefault();
        Recompute();
        RunSearch(Search.Text, quiet: true);
        RefreshAll(rebuildDetails: true);
        details.SyncComposer();
        UpdateHeader();
        ShowMapEmpty();
        TipForMap();
        // A map's version is usually written as "date · branch commit". People read the date: the rest shows on hover.
        var version = d.Doc.Version ?? "";
        var dated = version.Length >= 10 && DateOnly.TryParseExact(version[..10], "yyyy-MM-dd", out _);
        StVer.Text = version.Length == 0 ? "" : dated ? Tr.T("main-map-updated", ("version", version[..10])) : Tr.T("main-map-version", ("version", version));
        ToolTipService.SetToolTip(StVer, dated && version.Length > 10 ? version : null);
        if (d.Doc.Resolved.CheckIncomplete || d.Problems.Count > 0)
        {
            StProblems.Content = d.Doc.Resolved.CheckIncomplete
                ? "⚠ " + Tr.T("check-incomplete")
                : Tr.T("main-match-code", ("count", d.Problems.Count));
            ToolTipService.SetToolTip(StProblems, string.Join("\n", d.Problems.Take(15)));
            StProblems.Visibility = Visibility.Visible;
        }
        else StProblems.Visibility = Visibility.Collapsed;
        if (external) ShowMessage(Tr.T("main-map-file-changed-was"));
        if (first && sel.Count > 0 && select != null)
            DispatcherQueue.TryEnqueue(() => App.Guard(() => { if (view == "graph") graph.OpenAt(sel[0]); else Reveal(sel[0]); }));
        if (newModuleId is { } module && d.IsMod(module))
        {
            newModuleId = null;
            Select(new[] { module }, focus: module);
            Reveal(module, "modules");
        }
        // Saving waits for the first load, so what was just opened is saved now instead of only when the window closes.
        if (first) SaveStateLater();
        if (first && options.Shot != null) _ = TakeShot(options.Shot);
    }

    static List<string> Expand(MapData d, string spec)
    {
        var outp = new List<string>();
        foreach (var raw in spec.Split(new[] { ',', ' ', '，', '、' }, StringSplitOptions.RemoveEmptyEntries))
        {
            var token = raw.Trim();
            var parts = token.Split(new[] { "--", "–", "..", "~" }, StringSplitOptions.None);
            if (parts.Length != 2 && token.Count(c => c == '-') == 1 && !d.Has(token)) parts = token.Split('-');
            if (parts.Length == 2 && d.IsStep(parts[0]) && d.IsStep(parts[1]))
            {
                var order = d.Nodes.Select(n => n.Id).ToList();
                int a = order.IndexOf(parts[0]), b = order.IndexOf(parts[1]);
                if (a > b) (a, b) = (b, a);
                outp.AddRange(order.Skip(a).Take(b - a + 1));
            }
            else if (d.Has(token)) outp.Add(token);
            else if (d.StageById.TryGetValue(token, out var s)) outp.AddRange(s.Nodes.Select(n => n.Id));
        }
        return outp;
    }

    /// <param name="problem">Why the chosen map could not be read, or null when none was chosen.</param>
    void ShowEmpty(bool on, string? problem = null)
    {
        EmptyHost.Visibility = on ? Visibility.Visible : Visibility.Collapsed;
        PageHost.Visibility = MapHeader.Visibility = CanvasBack.Visibility = on ? Visibility.Collapsed : Visibility.Visible;
        if (!on)
        {
            EmptyHost.Child = null;
            ShowPage();
        }
        else if (problem == null)
        {
            // No project: the title bar says what its button does now.
            ShowProject(null);
            // One way in: a code folder. One with a map opens; one without gets a draft that an Agent draws and the person reviews.
            // The sample is for looking around first. A map kept outside its code still opens from the quiet link.
            var project = Kit.Primary("\uE8F4", Tr.T("menu-open-project"), StartCreateMap, Tr.T("main-pick-folder-with-code"));
            var sample = Kit.Secondary("\uE7BE", Tr.T("main-see-sample-project"), () => _ = OpenSample());
            var file = new HyperlinkButton { Content = Tr.T("main-open-map-file-kept"), Style = Res.Style("QuietLinkStyle"), HorizontalAlignment = HorizontalAlignment.Center };
            file.Click += (_, _) => OnOpen(this, new RoutedEventArgs());
            var panel = Kit.Empty("\uE8F4", Tr.T("main-start-from-project"), Tr.T("main-pick-folder-with-code-2"));
            var buttons = Kit.Row(8, project, sample);
            buttons.HorizontalAlignment = HorizontalAlignment.Center;
            buttons.Margin = new Thickness(0, 12, 0, 0);
            EmptyHost.Child = Kit.Fill(panel, buttons, file);
        }
        else
        {
            var panel = Kit.Empty("\uE783", Tr.T("main-map-can-t-be"), Tr.T("main-file-wasn-t-changed"));
            var open = Kit.Primary("\uE8F4", Tr.T("main-open-another-project"), StartCreateMap);
            // The title bar names the project that could not open, not the one open before it.
            ShowProject(mapPath != null ? FolderName(mapPath, repoPath) : null);
            var buttons = Kit.Row(8, open, Kit.Secondary("\uE72C", Tr.T("menu-reload"), () => _ = Reload(external: false)));
            buttons.HorizontalAlignment = HorizontalAlignment.Center;
            buttons.Margin = new Thickness(0, 12, 0, 0);
            // The project goes by its folder's name. Where the file is can be copied, for fixing it, by keyboard as well.
            UIElement? which = null;
            if (mapPath is { } path)
            {
                var name = Kit.Hint(Tr.T("main-project", ("folderName", FolderName(path, repoPath))));
                name.VerticalAlignment = VerticalAlignment.Center;
                var row = Kit.Row(4, name, Kit.IconButton("\uE8C8", Tr.T("main-copy-map-file-s"), () => CopyText(path, Tr.T("main-map-file-location-copied"))));
                row.HorizontalAlignment = HorizontalAlignment.Center;
                which = row;
            }
            EmptyHost.Child = Kit.Fill(panel, which, Kit.Selectable(Kit.Tone("danger", Tr.T("main-reason", ("problem", problem)))), buttons);
        }
        LayoutPane();
        UpdateCommands();
        ShowMapEmpty();
    }

    /// <summary>Only the map pages have the canvas and its header. The work pages use the whole area.</summary>
    void ShowPage()
    {
        MapHeader.Visibility = OnMap ? Visibility.Visible : Visibility.Collapsed;
        CanvasBack.Visibility = view == "graph" ? Visibility.Visible : Visibility.Collapsed;
        // The map's legend sits along the bottom edge, so the selection bar floats above it.
        FitSelectionSpace();
        Grid.SetRow(PageHost, OnMap ? 1 : 0);
        Grid.SetRowSpan(PageHost, OnMap ? 1 : 2);
    }

    // ------------------------------------------------------------------ views

    void SetView(string key, bool animate = true)
    {
        if (!pages.ContainsKey(key)) key = "graph";
        if (key == "team" && !TeamEnabled) key = "changes";
        var changed = key != view || pages[key].Visibility != Visibility.Visible;
        // A tip belongs to the page it points into.
        if (changed) CloseTip();
        bool switchSearch = (view == "guide") != (key == "guide");
        view = key;
        if (switchSearch) RunSearch(Search.Text, quiet: true);
        if (changed && key == "graph") TipForMap();
        State.View = key;
        foreach (var (k, p) in pages) p.Visibility = k == key ? Visibility.Visible : Visibility.Collapsed;
        PlaceDrill();
        navSync = true;
        Nav.SelectedItem = Nav.MenuItems.OfType<NavigationViewItem>().FirstOrDefault(i => (string)i.Tag == key);
        navSync = false;
        if (EmptyHost.Visibility != Visibility.Visible) ShowPage();
        if (changed && animate) Moves.Enter(pages[key], y: 20, milliseconds: 220);
        if (changed) FitSearch();
        if (key == "guide") { guide.Filter(Search.Text.Trim()); guide.Open(); }
        else if (key == "team") team.Opened();
        else if (key == "tasks" && Data != null) { guide.Open(); _ = tasks.OpenedAsync(); }
        else if (key == "changes") changes.Opened();
        else if (key == "flow") DispatcherQueue.TryEnqueue(() => App.Guard(() => { flow.Refresh(); if (sel.Count > 0) flow.Reveal(FocusId ?? sel[0], focus: false); }));
        else if (key == "modules") DispatcherQueue.TryEnqueue(() => App.Guard(() => { modules.Refresh(); var m = sel.FirstOrDefault(i => Data?.IsMod(i) == true); if (m != null) modules.Reveal(m, focus: false); }));
        LayoutPane();
        UpdateHeader();
        UpdateCommands();
        UpdateStatus();
        ShowMapEmpty();
        SaveStateLater();
    }

    void UpdateHeader()
    {
        ShowDraft();
        ShowMapUpdate();
        // Below the map the header names the layer and says what it holds.
        if (Drilling && view == "graph")
        {
            PageTitle.Text = drill.Path.LastOrDefault() ?? Tr.T("nav-graph");
            PageSub.Text = drill.Summary;
            PageSub.Visibility = PageSub.Text.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
            ToolTipService.SetToolTip(PageTitle, null);
            return;
        }
        PageTitle.Text = Tr.T("nav-" + view);
        var d = Data;
        if (d == null)
        {
            PageSub.Text = "";
            PageSub.Visibility = Visibility.Collapsed;
            ToolTipService.SetToolTip(PageTitle, null);
            return;
        }
        // The subtitle says where things stand; how the page is laid out is on the title's tooltip, not read on every visit.
        PageSub.Text = view switch
        {
            "flow" or "graph" => Tr.T("header-stages-steps", ("stages", d.Stages.Count), ("steps", d.Nodes.Count)),
            "modules" => d.Modules.Count > 0 ? Tr.T("header-modules", ("modules", d.Modules.Count), ("links", d.Doc.Resolved.Links.Sum(kv => kv.Value.Count))) : "",
            _ => "",
        };
        PageSub.Visibility = PageSub.Text.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
        FitHeader();
        ToolTipService.SetToolTip(PageTitle, view switch
        {
            "graph" => Tr.T("header-graph-tip"),
            "flow" => Tr.T("header-flow-tip"),
            _ => null,
        });
    }

    void UpdateCommands()
    {
        var open = mapPath != null;
        StatusBar.Visibility = Data != null ? Visibility.Visible : Visibility.Collapsed;
        var below = Drilling && view == "graph";
        var g = view == "graph" && Data != null && !below;
        ZoomBox.Visibility = AllEdgesBtn.Visibility = AddModuleBtn.Visibility = g ? Visibility.Visible : Visibility.Collapsed;
        // Requirement states show on the flow list too, so their switch stays reachable there. Below the map they do not apply.
        GraphCommands.Visibility = Data != null && view is "graph" or "flow" && !below ? Visibility.Visible : Visibility.Collapsed;
        ReloadItem.IsEnabled = RevealItem.IsEnabled = RepoItem.IsEnabled = open;
        PaneToggle.IsEnabled = Data != null;
        // Without a project there is nothing to ask for and nowhere to go: the request button goes and the pages are off.
        // Requirements and tasks belong to the strict workflow, an extension; everything else is the core and always there.
        var strict = Strict;
        BusinessBtn.Visibility = Data != null && strict ? Visibility.Visible : Visibility.Collapsed;
        TasksNav.Visibility = strict ? Visibility.Visible : Visibility.Collapsed;
        StrictItem.IsChecked = strict;
        TeamItem.IsChecked = TeamEnabled;
        TeamNav.Visibility = TeamEnabled ? Visibility.Visible : Visibility.Collapsed;
        ExtensionsMenu.IsEnabled = Host.Connected;
        foreach (var item in Nav.MenuItems.OfType<NavigationViewItem>()) item.IsEnabled = Data != null;
        RolesItem.IsEnabled = AgentsItem.IsEnabled = ActivityItem.IsEnabled = Data != null && Host.Connected;
        selection.Refresh(OnMap && Data != null && EmptyHost.Visibility != Visibility.Visible);
        FitHeader();
        FitSelectionSpace();
        TipForSelection();
    }

    void UpdateStatus()
    {
        var d = Data;
        if (d == null) return;
        StTrace.Visibility = OnMap ? Visibility.Visible : Visibility.Collapsed;
        StTrace.Text = TraceDir != null && sel.Count > 0 ? (Traced.Count > 0 ? Tr.T("main-text", ("traceName", TraceName), ("count", Traced.Count)) : Tr.T("main-no", ("traceName", TraceName)))
            : Matches != null ? Tr.T("main-text-2", ("count", Matches.Count)) : "";
    }

    void RefreshAll(bool rebuildDetails = false)
    {
        graph.Refresh();
        flow.Refresh();
        modules.Refresh();
        if (rebuildDetails) details.Rebuild();
        chat.SelectionChanged();
        UpdateCommands();
        UpdateStatus();
    }

    // ------------------------------------------------------------------ selection, trace, search

    public void ClickItem(string id, bool shift, bool ctrl)
    {
        var d = Data;
        if (d == null || !d.Has(id)) return;
        if (shift && anchor != null && d.LineOf(anchor).SequenceEqual(d.LineOf(id)))
        {
            var line = d.LineOf(id);
            int a = line.IndexOf(anchor), b = line.IndexOf(id);
            if (a > b) (a, b) = (b, a);
            Select(line.Skip(a).Take(b - a + 1), focus: id, keepAnchor: true);
        }
        else if (ctrl)
        {
            var ids = SelSet.Contains(id) ? sel.Where(x => x != id).ToList() : sel.Append(id).ToList();
            Select(ids, focus: id);
            anchor = id;
        }
        else Select(new[] { id }, focus: id);
    }

    public void Select(IEnumerable<string> ids, string? focus = null, bool keepAnchor = false)
    {
        var d = Data;
        if (d == null) return;
        sel = d.SortIds(ids);
        SelSet = new(sel);
        if (!keepAnchor) anchor = sel.FirstOrDefault();
        FocusId = focus ?? sel.FirstOrDefault();
        Recompute();
        RefreshAll(rebuildDetails: true);
        State.Sel = sel;
        SaveStateLater();
    }

    public void SetFocusId(string id)
    {
        FocusId = id;
        graph.Refresh();
    }

    public void ClearSelection() => Select(Array.Empty<string>());

    public void SetTrace(string direction)
    {
        TraceDir = TraceDir == direction ? null : direction;
        Recompute();
        RefreshAll(rebuildDetails: true);
        // A trace that reaches nothing says so where the person is looking, instead of dimming the whole map.
        if (TraceDir != null && sel.Count > 0 && Traced.Count == 0)
            ShowMessage(Tr.T("main-no-2", ("join", string.Join(Tr.T("list-sep"), sel.Take(3))), ("sel", (sel.Count > 3 ? Tr.T("main-others") : "")), ("traceName", TraceName)));
    }

    string TraceName => TraceDir == "down" ? Tr.T("details-downstream") : Tr.T("details-upstream");

    void Recompute()
    {
        Traced = Data != null && TraceDir != null && sel.Count > 0 ? Data.Reach(sel, TraceDir) : new();
        if (TraceDir != null && sel.Count > 0 && Traced.Count > 0) Highlight = new HashSet<string>(sel.Concat(Traced.Keys));
        else Highlight = Matches;
    }

    void ClearAll()
    {
        if (!string.IsNullOrEmpty(Search.Text)) Search.Text = "";
        Matches = null;
        TraceDir = null;
        Select(Array.Empty<string>());
    }

    void RunSearch(string text, bool quiet = false)
    {
        var d = Data;
        var q = text.Trim();
        if (view == "guide")
        {
            // The feature list includes tracked pages that have no step ID.
            // Never offer an unrelated step as a suggestion or default action.
            Search.ItemsSource = null;
            guide.Filter(q);
            return;
        }
        Matches = d == null || q.Length == 0 ? null : d.Search(q);
        Recompute();
        if (!quiet) RefreshAll();
        if (d != null && Matches != null)
            Search.ItemsSource = Matches.OrderBy(i => d.Rank.GetValueOrDefault(i, int.MaxValue)).Take(10).Select(i => $"{i}  {d.Title(i)}").ToList();
        else Search.ItemsSource = null;
    }

    void OnSearchChanged(AutoSuggestBox sender, AutoSuggestBoxTextChangedEventArgs args)
    {
        if (args.Reason == AutoSuggestionBoxTextChangeReason.UserInput || sender.Text.Length == 0) RunSearch(sender.Text);
    }

    void OnSearchSubmitted(AutoSuggestBox sender, AutoSuggestBoxQuerySubmittedEventArgs args)
    {
        if (view == "guide") { guide.Filter(sender.Text.Trim()); return; }
        var d = Data;
        if (d == null) return;
        string? id = (args.ChosenSuggestion as string)?.Split("  ")[0];
        id ??= Matches?.OrderBy(i => d.Rank.GetValueOrDefault(i, int.MaxValue)).FirstOrDefault();
        if (id != null && d.Has(id)) { Select(new[] { id }); Reveal(id); }
    }

    void OnFocusSearch(KeyboardAccelerator sender, KeyboardAcceleratorInvokedEventArgs args)
    {
        Search.Focus(FocusState.Keyboard);
        args.Handled = true;
    }

    public void Reveal(string id, string? target = null)
    {
        var d = Data;
        if (d == null) return;
        // Showing something on the map leaves the layers below it.
        if (Drilling) DrillTo(0);
        target ??= view switch
        {
            "graph" => "graph",
            _ => d.IsMod(id) ? "modules" : "flow",
        };
        if (target != view) SetView(target);
        switch (target)
        {
            case "graph": DispatcherQueue.TryEnqueue(() => App.Guard(() => graph.Reveal(id))); break;
            case "flow": flow.Reveal(id); break;
            case "modules": modules.Reveal(id); break;
        }
    }

    // ------------------------------------------------------------------ commands

    public async Task ModuleAdded(string path, string id)
    {
        if (!string.Equals(path, mapPath, StringComparison.OrdinalIgnoreCase)) return;
        newModuleId = id;
        await Reload(external: false);
    }

    public void CopyText(string text, string message)
    {
        var pkg = new DataPackage();
        pkg.SetText(text);
        Clipboard.SetContent(pkg);
        Clipboard.Flush();
        ShowMessage(message);
    }

    public void CopyBrief()
    {
        if (Data == null || sel.Count == 0) return;
        CopyOrder(Data.Brief(sel, State.Action, State.Goals, State.Note), sel, Data.Label(sel), Tr.T("main-copied-change-order-for", ("label", Data.Label(sel))));
    }

    /// <summary>
    /// Copies an order and remembers what it covers, so the changes page can tell what an agent changed outside it. The
    /// next order replaces it.
    /// </summary>
    public void CopyOrder(string text, IEnumerable<string> ids, string label, string message, IEnumerable<string>? files = null)
    {
        CopyText(text, message);
        if (Data is not { } d || Host.Get<ProjectState>("project") == null) return;
        var scope = d.ScopeFiles(ids).Concat(files ?? []).Where(f => f.Length > 0).Distinct(StringComparer.Ordinal).ToList();
        if (scope.Count > 0) _ = Quietly("orderScope", new { files = scope, label });
    }

    /// <summary>Whether team collaboration is turned on.</summary>
    public bool TeamEnabled => Host.Get<ExtensionsState>("extensions")?.Team == true;
    public void OpenTeamRuns() { SetView("team"); team.ShowRuns(); }
    async void OnTeamExtension(object sender, RoutedEventArgs e)
    {
        if (!await Ask("setExtension", new { name = "team", on = TeamItem.IsChecked })) UpdateCommands();
    }
    public async Task<string?> PickSignalFile(bool runtime)
    {
        var picker = new FileOpenPicker { ViewMode = PickerViewMode.List };
        string[] extensions = runtime ? [".exe"] : [".py", ".js", ".mjs", ".cjs", ".ts", ".cts", ".mts"];
        foreach (var ext in extensions) picker.FileTypeFilter.Add(ext);
        InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
        return (await picker.PickSingleFileAsync())?.Path;
    }

    public async Task<string?> PickTeamFile(bool save)
    {
        if (Environment.GetEnvironmentVariable("ARCHMAP_TEST_PICK_TEAM_FILE") is { Length: > 0 } chosen) return chosen;
        if (save)
        {
            var picker = new FileSavePicker { SuggestedFileName = "team" };
            picker.FileTypeChoices.Add("JSON", [".json"]);
            InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
            return (await picker.PickSaveFileAsync())?.Path;
        }
        var open = new FileOpenPicker();
        open.FileTypeFilter.Add(".json");
        InitializeWithWindow.Initialize(open, WindowNative.GetWindowHandle(this));
        return (await open.PickSingleFileAsync())?.Path;
    }
    /// <summary>Whether the strict workflow (requirements, dispatch, tasks, review) is turned on.</summary>
    public bool Strict => Host.Get<ExtensionsState>("extensions")?.Strict == true;

    /// <summary>The pages the navigation shows, in order, for Ctrl+1 … 6.</summary>
    string[] NavViews() => ["graph", "flow", "modules", "todo", "changes", .. (Strict ? new[] { "tasks" } : Array.Empty<string>()), .. (TeamEnabled ? new[] { "team" } : Array.Empty<string>())];

    public void ShowChanges(string? step)
    {
        SetView("changes");
        changes.Show(step);
    }

    async void OnStrictExtension(object sender, RoutedEventArgs e)
    {
        if (!await Ask("setExtension", new { name = "strict", on = StrictItem.IsChecked })) UpdateCommands();
    }

    public void OpenCode(string anchor)
    {
        if (Data == null) return;
        var (file, name) = MapData.SplitAnchor(anchor);
        var path = Data.DiskPath(file);
        if (!File.Exists(path)) { ShowMessage(Tr.T("main-file-not-found", ("path", path)), error: true); return; }
        int line = 0;
        if (name.Length > 0)
        {
            var last = name.Split('.', ':').Last();
            try
            {
                var lines = File.ReadAllLines(path);
                for (int i = 0; i < lines.Length; i++)
                {
                    var l = lines[i];
                    if (l.Contains(last) && (l.Contains(last + "(") || l.Contains("def " + last) || l.Contains("class " + last) || l.Contains(last + " =") || l.Contains(last + "=")))
                    {
                        line = i + 1;
                        if (!l.TrimEnd().EndsWith(';')) break;
                    }
                }
            }
            catch { }
        }
        Launch(path, line);
    }

    /// <summary>Opens a file in VS Code at a line, or with Windows when VS Code is not there.</summary>
    void Launch(string path, int line)
    {
        try
        {
            var code = FindOnPath("code.cmd");
            if (code != null)
            {
                Process.Start(new ProcessStartInfo("cmd.exe", $"/c \"\"{code}\" -g \"{path}{(line > 0 ? ":" + line : "")}\"\"") { CreateNoWindow = true, UseShellExecute = false });
                return;
            }
            Process.Start(new ProcessStartInfo(path) { UseShellExecute = true });
        }
        catch (Exception e) { ShowMessage(Tr.T("main-can-t-open", ("message", e.Message)), error: true); }
    }

    static string? FindOnPath(string exe) =>
        (Environment.GetEnvironmentVariable("PATH") ?? "").Split(';', StringSplitOptions.RemoveEmptyEntries)
            .Select(dir => { try { return Path.Combine(dir.Trim(), exe); } catch { return ""; } })
            .FirstOrDefault(File.Exists);

    public void OpenMenu(string id, UIElement target, Point at)
    {
        var d = Data;
        if (d == null) return;
        var m = new MenuFlyout();
        MenuFlyoutItem Item(string text, Symbol? icon, Action act, string? keys = null, string? glyph = null)
        {
            var it = new MenuFlyoutItem { Text = text };
            if (glyph != null) it.Icon = new FontIcon { Glyph = glyph };
            else if (icon != null) it.Icon = new SymbolIcon(icon.Value);
            if (keys != null) it.KeyboardAcceleratorTextOverride = keys;
            it.Click += (_, _) => act();
            return it;
        }
        m.Items.Add(Item(Tr.T("main-trace-downstream"), null, () => { if (TraceDir != "down") SetTrace("down"); }, "D", "\uE74B"));
        m.Items.Add(Item(Tr.T("main-trace-upstream"), null, () => { if (TraceDir != "up") SetTrace("up"); }, "U", "\uE74A"));
        m.Items.Add(new MenuFlyoutSeparator());
        m.Items.Add(Item(Tr.T("details-copy-change-order"), Symbol.Copy, CopyBrief, "Ctrl+C"));
        m.Items.Add(Item(Tr.T("main-add-do-list"), Symbol.Add, () => _ = AddToTodo(), "Ctrl+Enter"));
        m.Items.Add(Item(Tr.T("main-copy-ids"), null, () => CopyText(d.Label(sel), Tr.T("main-copied", ("label", d.Label(sel)))), null, "\uE8C8"));
        if (d.IsStep(id) && IsAssembly && d.ById[id].From != null)
            m.Items.Add(Item(Tr.T("main-how-use"), null, () => _ = EditPlan(id), null, "\uE70F"));
        else if (d.IsStep(id) && !IsAssembly)
            m.Items.Add(Item(Tr.T("main-add-new-project"), null, () => _ = AddToNewProject(sel.Count > 0 ? sel : [id]), null, "\uE710"));
        var code = d.CodeOf(id);
        if (code.Count > 0)
        {
            var anchors = string.Join("\n", code.Select(a => { var (f, n) = MapData.SplitAnchor(a); return d.FullPath(f) + (n.Length > 0 ? "  " + n : ""); }));
            m.Items.Add(Item(Tr.T("details-copy-code-location-2"), null, () => CopyText(anchors, Tr.T("details-code-location-copied")), null, "\uE8C8"));
            var sub = new MenuFlyoutSubItem { Text = Tr.T("main-open-code"), Icon = new FontIcon { Glyph = "\uE943" } };
            foreach (var a in code.Take(12)) sub.Items.Add(Item(a, null, () => OpenCode(a)));
            m.Items.Add(sub);
        }
        m.Items.Add(new MenuFlyoutSeparator());
        if (d.IsStep(id))
        {
            if (view != "flow") m.Items.Add(Item(Tr.T("main-show-in-flow"), Symbol.List, () => Reveal(id, "flow")));
            if (view != "graph") m.Items.Add(Item(Tr.T("main-show-on-map"), Symbol.Map, () => Reveal(id, "graph")));
            m.Items.Add(Item(Tr.T("main-select-whole-stage"), Symbol.SelectAll, () => Select(d.StageOf[id].Nodes.Select(n => n.Id), focus: id), "Ctrl+A"));
        }
        else
        {
            if (view != "modules") m.Items.Add(Item(Tr.T("main-show-in-interfaces"), Symbol.Link, () => Reveal(id, "modules")));
            if (view != "graph") m.Items.Add(Item(Tr.T("main-show-on-map"), Symbol.Map, () => Reveal(id, "graph")));
            if (d.Users.TryGetValue(id, out var users) && users.Count > 0)
                m.Items.Add(Item(Tr.T("main-select-use", ("count", users.Count)), Symbol.SelectAll, () => Select(users.Select(u => u.Step), focus: users[0].Step)));
        }
        m.ShowAt(target, new Microsoft.UI.Xaml.Controls.Primitives.FlyoutShowOptions { Position = at });
    }

    public void ShowMessage(string text, bool error = false)
    {
        // An InfoBar that opens is read out by itself; one already open that only changes its text is not.
        text = TeamWords.Error(text);
        var wasOpen = Info.IsOpen;
        Info.Severity = error ? InfoBarSeverity.Error : InfoBarSeverity.Success;
        Info.Message = text;
        Info.IsOpen = true;
        Moves.Enter(Info, y: 16, milliseconds: 220);
        if (wasOpen) Kit.Announce(Info, text);
        infoTimer.Interval = TimeSpan.FromMilliseconds(error ? 9000 : 3200);
        infoTimer.Restart();
    }

    // ------------------------------------------------------------------ state

    public void SaveStateLater() => saveTimer.Restart();

    void SaveState()
    {
        if (StoreState() is { } problem) ShowMessage(problem, error: true);
    }

    string? StoreState()
    {
        // Until the map has loaded, the selection is empty, and saving that would replace what was remembered.
        if (Data is not { } map || firstLoad) return null;
        State.View = view;
        State.Sel = sel;
        State.AllEdges = graph.AllEdges;
        return State.Save(map.StateKey) switch
        {
            StateSave.Conflict => Tr.T("window-state-conflict"),
            StateSave.Unavailable => Tr.T("window-state-unavailable"),
            _ => null,
        };
    }

    Task<bool> DiscardState(string problem) =>
        Confirm(Tr.T("window-state-unsaved"), problem, Tr.T("window-state-discard"));

    // ------------------------------------------------------------------ event handlers

    void OnPaneToggle(TitleBar sender, object args) => Nav.IsPaneOpen = !Nav.IsPaneOpen;

    void OnNavSelection(NavigationView sender, NavigationViewSelectionChangedEventArgs args)
    {
        if (navSync) return;
        if (args.SelectedItem is NavigationViewItem { Tag: string key } && pages.ContainsKey(key)) SetView(key);
    }

    void OnFit(object sender, RoutedEventArgs e) => graph.Fit();
    async void OnSignals(object sender, RoutedEventArgs e)
    {
        if (Data is { } map) await SignalPanel.Show(this, map);
        graph.Refresh();
        details.Rebuild();
    }
    async void OnAddModule(object sender, RoutedEventArgs e) => await modules.ShowAddModuleAsync();
    void OnAllEdges(object sender, RoutedEventArgs e) { graph.AllEdges = AllEdgesBtn.IsChecked == true; State.AllEdges = graph.AllEdges; graph.Refresh(); SaveStateLater(); }
    void OnReload(object sender, RoutedEventArgs e) => _ = Reload(external: false);
    void OnZoomIn(object sender, RoutedEventArgs e) => graph.ZoomBy(1.25);
    void OnZoomOut(object sender, RoutedEventArgs e) => graph.ZoomBy(0.8);

    void OnProblems(object sender, RoutedEventArgs e)
    {
        ShowProblems();
    }

    void OnReveal(object sender, RoutedEventArgs e)
    {
        if (mapPath != null) Process.Start(new ProcessStartInfo("explorer.exe", $"/select,\"{mapPath}\"") { UseShellExecute = false });
    }

    async void OnOpen(object sender, RoutedEventArgs e)
    {
        var picker = new FileOpenPicker { SuggestedStartLocation = PickerLocationId.DocumentsLibrary, ViewMode = PickerViewMode.List };
        picker.FileTypeFilter.Add(".json");
        InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
        var file = await picker.PickSingleFileAsync();
        if (file != null) await OpenMap(file.Path);
    }

    /// <summary>Continues where the user left off. The host remembers each map with the checkout it was opened with.</summary>
    async Task OpenLast()
    {
        Loading.IsActive = true;
        await Connect();
        await ReadRecent();
        Loading.IsActive = false;
        // The user may already have chosen a map while the host was starting.
        if (mapPath != null) return;
        if (recent.FirstOrDefault() is { } last) await OpenMap(last.Map, last.Repo);
        else
        {
            ShowEmpty(true);
            // With a new profile there is no first map load to start capture.
            if (options.Shot is { } shot) await TakeShot(shot);
        }
    }

    /// <summary>For a map kept outside its code: ties it to a checkout, and the recent list keeps the pair.</summary>
    async void OnChooseRepo(object sender, RoutedEventArgs e)
    {
        if (mapPath is not { } map) return;
        var picker = new FolderPicker { SuggestedStartLocation = PickerLocationId.DocumentsLibrary };
        picker.FileTypeFilter.Add("*");
        InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
        if (await picker.PickSingleFolderAsync() is { } folder) await OpenMap(map, folder.Path);
    }

    List<RecentMap> recent = [];

    bool SameMap(string path) => mapPath != null && string.Equals(Path.GetFullPath(path), mapPath, StringComparison.OrdinalIgnoreCase);

    /// <summary>The map is the open one and it loaded. OpenMap names the map before reading it, so the name alone says less.</summary>
    bool Opened(string path) => SameMap(path) && Data != null;

    static string Plain(string path) => path.StartsWith(@"\\?\") && !path.StartsWith(@"\\?\UNC") ? path[4..] : path;

    async Task ReadRecent()
    {
        if (!Host.Connected) return;
        try
        {
            var rows = (await Host.CallAsync("recent")).Deserialize<List<RecentMap>>(HostClient.Json) ?? [];
            recent = rows.Select(row => row with { Map = Plain(row.Map), Repo = row.Repo == null ? null : Plain(row.Repo) }).ToList();
        }
        catch (Exception e) when (e is HostClient.HostError or JsonException) { }
    }

    /// <summary>
    /// The title bar's project button. What it shows and what a screen reader hears agree: the project's name and that the
    /// button switches projects, or, with none, that it opens one.
    /// </summary>
    void ShowProject(string? name)
    {
        // A project without a name is shown as no project, never as " — 架构地图".
        if (string.IsNullOrWhiteSpace(name)) name = null;
        shownProject = name;
        ProjectName.Text = name ?? Tr.T("title-open-project");
        // The window and the taskbar name the same project as the button.
        Title = name != null ? $"{name} — {Tr.T("app-name")}" : Tr.T("app-name");
        AutomationProperties.SetName(ProjectBtn, name != null ? Tr.T("title-switch-project", ("name", name)) : Tr.T("title-open-project"));
        ToolTipService.SetToolTip(ProjectBtn, name != null ? Tr.T("title-project-tip", ("name", name)) : Tr.T("title-open-project-tip"));
        _ = RefreshTray();
    }

    static string FolderName(string map, string? repo)
    {
        var folder = (repo ?? Path.GetDirectoryName(map) ?? map).TrimEnd('\\', '/');
        // A map usually sits in the project's docs folder.
        if (repo == null && string.Equals(Path.GetFileName(folder), "docs", StringComparison.OrdinalIgnoreCase)) folder = Path.GetDirectoryName(folder) ?? folder;
        return Path.GetFileName(folder) is { Length: > 0 } name ? name : folder;
    }

    void FillRecent()
    {
        ProjectMenu.Items.Clear();
        FillAssembly();
        FillRepoGroup();
        foreach (var entry in recent.Where(e => !SameMap(e.Map) || !string.Equals(e.Repo, repoPath, StringComparison.OrdinalIgnoreCase)).Take(10))
        {
            // A project goes by the name of its folder. Where that folder is shows on hover.
            var it = new MenuFlyoutItem { Text = FolderName(entry.Map, entry.Repo) };
            ToolTipService.SetToolTip(it, entry.Repo == null ? entry.Label : Tr.T("main-code-repository", ("label", entry.Label), ("repo", entry.Repo)));
            it.Click += (_, _) => _ = OpenMap(entry.Map, entry.Repo);
            ProjectMenu.Items.Add(it);
        }
        // The host knows which checkout each map was opened with. Its list is ready the next time this menu opens.
        _ = ReadRecent();
        if (ProjectMenu.Items.Count > 0) ProjectMenu.Items.Add(new MenuFlyoutSeparator());
        var project = new MenuFlyoutItem { Text = Tr.T("menu-open-project"), Icon = new FontIcon { Glyph = "\uE8F4" } };
        project.Click += OnCreateMap;
        ProjectMenu.Items.Add(project);
        var open = new MenuFlyoutItem { Text = Tr.T("menu-open-map"), Icon = new FontIcon { Glyph = "\uE8E5" } };
        open.Click += OnOpen;
        ProjectMenu.Items.Add(open);
    }

    async void OnKeys(object sender, RoutedEventArgs e)
    {
        var grid = new Grid { ColumnSpacing = 24, RowSpacing = 8 };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        for (int i = 0; i < KeyList.Length; i++)
        {
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            var k = new Border
            {
                Background = (Brush)Application.Current.Resources["ControlFillColorSecondaryBrush"], CornerRadius = new CornerRadius(4), Padding = new Thickness(8, 2, 8, 2),
                BorderBrush = (Brush)Application.Current.Resources["ControlStrokeColorDefaultBrush"], BorderThickness = new Thickness(1), HorizontalAlignment = HorizontalAlignment.Left,
                Child = new TextBlock { Text = KeyList[i].Keys, FontSize = 12 },
            };
            var v = new TextBlock { Text = KeyList[i].What, VerticalAlignment = VerticalAlignment.Center };
            Grid.SetRow(k, i); Grid.SetRow(v, i); Grid.SetColumn(v, 1);
            grid.Children.Add(k); grid.Children.Add(v);
        }
        var dlg = new ContentDialog
        {
            Title = Tr.T("menu-keys"), CloseButtonText = Tr.T("library-close"), DefaultButton = ContentDialogButton.Close,
            Content = new ScrollViewer { Content = grid, MaxHeight = 520 },
        };
        await ShowDialog(dlg);
    }

    static bool IsTextInput(object? element) =>
        element is TextBox or AutoSuggestBox or PasswordBox or RichEditBox or ComboBox or NumberBox ||
        (element is FrameworkElement fe && (fe.Parent is AutoSuggestBox || fe.Name == "TextBox"));

    void OnPreviewKeyDown(object sender, KeyRoutedEventArgs e)
    {
        var ctrl = InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Control).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);
        var shift = InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Shift).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);
        var focused = FocusManager.GetFocusedElement(Root.XamlRoot);
        var typing = IsTextInput(focused);
        var alt = InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Menu).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);
        if (ctrl && !shift && !alt && !typing && TrayShown && e.Key is VirtualKey.Z or VirtualKey.Y)
        {
            // While the assembly tray shows, Ctrl+Z and Ctrl+Y undo and redo what was done to the new project.
            _ = TrayUndo(e.Key == VirtualKey.Z);
            e.Handled = true;
            return;
        }
        if (alt && !typing && e.Key is VirtualKey.Left or VirtualKey.Right)
        {
            // Back and forward through the maps opened, across the repositories of a group; below the map, back is up.
            if (e.Key == VirtualKey.Left && Drilling && view == "graph") { DrillUp(); e.Handled = true; return; }
            if (WalkTrail(e.Key == VirtualKey.Left ? -1 : 1)) { e.Handled = true; return; }
        }
        if (ctrl && shift && e.Key == VirtualKey.F)
        {
            // Ctrl+Shift+F: the module library, across the repo group.
            _ = ShowLibrary();
            e.Handled = true;
            return;
        }
        if (ctrl && shift && e.Key is >= VirtualKey.Number1 and <= VirtualKey.Number9)
        {
            // Ctrl+Shift+1 … 9: the repo group's repositories, in order.
            e.Handled = RepoShortcut(e.Key - VirtualKey.Number1);
            return;
        }
        if (ctrl && e.Key is >= VirtualKey.Number1 and <= VirtualKey.Number7)
        {
            // Like the navigation it stands for, it goes nowhere until a project is open.
            var keys = NavViews();
            if (Data != null && e.Key - VirtualKey.Number1 < keys.Length) SetView(keys[e.Key - VirtualKey.Number1]);
            e.Handled = true;
            return;
        }
        if (ctrl && e.Key == VirtualKey.Enter)
        {
            if (chat.OwnsFocus(focused)) return;
            // Elsewhere the shortcut would quietly add whatever is still selected on the map.
            if (!OnMap) return;
            _ = AddToTodo();
            e.Handled = true;
            return;
        }
        if (e.Key == VirtualKey.F6)
        {
            CyclePanes(shift ? -1 : 1);
            e.Handled = true;
            return;
        }
        if (typing)
        {
            if (e.Key == VirtualKey.Escape && focused is FrameworkElement fe && (fe == Search || fe.Parent is AutoSuggestBox || IsInside(fe, Search)))
            {
                if (!string.IsNullOrEmpty(Search.Text)) { Search.Text = ""; RunSearch(""); }
                else pages[view].Focus(FocusState.Programmatic);
                e.Handled = true;
            }
            return;
        }
        if (ctrl && shift && e.Key == VirtualKey.C) { todo.CopySelected(); e.Handled = true; return; }
        if (!OnMap) return;
        if (ctrl && e.Key == VirtualKey.C && sel.Count > 0) { CopyBrief(); e.Handled = true; return; }
        if (ctrl && e.Key == VirtualKey.A && Data != null && FocusId != null && Data.IsStep(FocusId))
        {
            Select(Data.StageOf[FocusId].Nodes.Select(n => n.Id), focus: FocusId);
            e.Handled = true;
            return;
        }
        if (!ctrl && e.Key == VirtualKey.D && sel.Count > 0) { SetTrace("down"); e.Handled = true; return; }
        if (!ctrl && e.Key == VirtualKey.U && sel.Count > 0) { SetTrace("up"); e.Handled = true; return; }
        if (e.Key == VirtualKey.Escape)
        {
            // Esc that closes a menu, flyout or dialog only closes it
            if (VisualTreeHelper.GetOpenPopupsForXamlRoot(Root.XamlRoot).Count > 0) return;
            ClearAll();
            e.Handled = true;
            return;
        }
        // the map's own keys work wherever focus is, except in the lists, menus and panes that use arrows themselves
        if (view == "graph" && GraphKeysAllowed(focused) && graph.HandleKey(e))
            return;
        if ((e.Key == VirtualKey.Application || (shift && e.Key == VirtualKey.F10)) && FocusId != null)
        {
            if (view == "graph") OpenMenu(FocusId, graph, new Point(graph.ActualWidth / 2, graph.ActualHeight / 2));
            e.Handled = true;
        }
    }

    bool GraphKeysAllowed(object? focused) =>
        focused is not DependencyObject d ||
        (d is not NavigationViewItem && !IsInside(d, PaneHost) && !IsInside(d, MapHeader) && !IsInside(d, SelectionHost) && !IsInside(d, StripHost) && !IsInside(d, AppTitleBar) && !IsInside(d, StatusBar));

    static bool IsInside(DependencyObject child, DependencyObject parent)
    {
        for (var p = child; p != null; p = VisualTreeHelper.GetParent(p)) if (p == parent) return true;
        return false;
    }

    void CyclePanes(int step)
    {
        var zones = new List<Control> { Search };
        if (pages[view] is Control page) zones.Add(page);
        if (PaneHost.Visibility == Visibility.Visible) zones.Add(chat.Visibility == Visibility.Visible ? chat : details);
        var focused = FocusManager.GetFocusedElement(Root.XamlRoot) as DependencyObject;
        int cur = focused == null ? -1 : zones.FindIndex(z => IsInside(focused, z));
        var next = zones[((cur + step) % zones.Count + zones.Count) % zones.Count];
        if (next == details) details.FocusFirst();
        else if (next == chat) chat.FocusInput();
        else next.Focus(FocusState.Keyboard);
    }

    // ------------------------------------------------------------------ screenshot (for checking the UI)

    async Task TakeShot(string path)
    {
        try
        {
            if (SamePath(mapPath, path) || SamePath(Data?.Doc.Map, path))
                throw new IOException("The preview cannot replace its map");
            var delay = int.TryParse(Environment.GetEnvironmentVariable("ARCHMAP_SHOT_DELAY"), out var ms) && ms >= 0 ? ms : 1600;
            await Task.Delay(delay);
            if (AppWindow.Presenter is OverlappedPresenter { State: OverlappedPresenterState.Minimized } op)
            {
                op.Restore(false);
                await Task.Delay(250);
            }
            // Mica is supplied by the compositor, outside the XAML tree.
            Root.Background = new SolidColorBrush(Root.ActualTheme == ElementTheme.Dark
                ? Windows.UI.Color.FromArgb(255, 32, 32, 32) : Windows.UI.Color.FromArgb(255, 243, 243, 243));
            Root.UpdateLayout();
            await Shot.CaptureAsync(Root, path);
        }
        catch (Exception e) { Shot.Fail(path, e); }
        finally { Close(); }
    }
}

/// <summary>A restartable one-shot timer on the UI thread.</summary>
public sealed class DispatcherQueueTimerWrapper
{
    readonly Microsoft.UI.Dispatching.DispatcherQueueTimer timer;
    public DispatcherQueueTimerWrapper(Microsoft.UI.Dispatching.DispatcherQueue q, TimeSpan interval, Action act)
    {
        timer = q.CreateTimer();
        timer.Interval = interval;
        timer.IsRepeating = false;
        timer.Tick += (_, _) => App.Guard(act);
    }
    public TimeSpan Interval { get => timer.Interval; set => timer.Interval = value; }
    public void Restart() { timer.Stop(); timer.Start(); }
    public void Stop() => timer.Stop();
}
