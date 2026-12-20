using System.Text.Json;
using ArchMap.Model;
using ArchMap.Ui;
using ArchMap.Views;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.System;

namespace ArchMap;

/// <summary>The part of the window that talks to the task host: pages, right pane, activity strip and status bar.</summary>
public sealed partial class MainWindow
{
    public HostClient Host { get; }
    readonly ActivityStrip strip;
    readonly SelectionBar selection;
    readonly TodoPage todo;
    readonly TasksPage tasks;
    readonly TeamPage team;
    readonly ChangesPage changes;
    readonly ChatPane chat;
    readonly SemaphoreSlim dialogs = new(1);
    // On the to-do and task pages the content comes first, so the pane starts closed there.
    bool paneOnWork, paneOverlay, overlayOpen, closeConfirmed;
    string? hostRevision;
    CancellationTokenSource? overlayRead;
    FileSystemWatcher? activityWatch;

    bool OnMap => view is "graph" or "flow" or "modules";

    void WireHost()
    {
        Host.Changed += OnHostState;
        RunOverlay.Read += ShareActivity;
        Closed += (_, _) => RunOverlay.Read -= ShareActivity;
        Host.Message += (tone, text) => ShowMessage(text, error: tone is "danger" or "warn");
        Host.Copy += text => CopyText(text, Tr.T("hostui-copied"));
        Host.Navigate += (page, trial) =>
        {
            // The host opens Tasks after it has successfully created the reviewed copy.
            if (trial) guide.FinishTrial();
            GoTo(page);
        };
        // A restarted host has none of the activity the window read, so the next reading is shared again.
        Host.Lost += text => { sharedRevision = null; guide.UpdateActions(); strip.ShowLost(text); todo.Refresh(); tasks.Refresh(); chat.Refresh(); };
        strip.Reconnect += () => _ = Connect();
        Activated += (_, e) =>
        {
            if (e.WindowActivationState == WindowActivationState.Deactivated || mapPath == null) return;
            // Code may have changed outside, so both answers are read again instead of being trusted.
            if (Host.Connected) _ = Quietly("refreshRepo");
            activityTimer.Restart();
        };
        AppWindow.Closing += OnClosing;
        for (var i = 0; i < 6; i++)
        {
            var index = i;
            var key = new KeyboardAccelerator { Key = VirtualKey.Number1 + i, Modifiers = VirtualKeyModifiers.Menu };
            key.Invoked += (_, e) => e.Handled = ToggleTag(index);
            Root.KeyboardAccelerators.Add(key);
        }
        Root.KeyboardAcceleratorPlacementMode = KeyboardAcceleratorPlacementMode.Hidden;
    }

    // Nothing to fold or unfold until a project's page is showing.
    bool ToggleTag(int index) => Data != null && EmptyHost.Visibility != Visibility.Visible && view switch
    {
        "tasks" => tasks.ToggleTag(index),
        "todo" => todo.ToggleTag(index),
        _ => PaneHost.Visibility == Visibility.Visible && details.Visibility == Visibility.Visible && details.ToggleTag(index),
    };

    // ------------------------------------------------------------------ connection

    async Task Connect()
    {
        try
        {
            await Host.StartAsync();
            // The background service says its words in the window's language.
            if (Tr.Current != "zh-CN") await Quietly("setLanguage", new { code = Tr.Current });
            strip.ShowLost(null);
            if (mapPath != null) await OpenInHost(mapPath);
            // The map may have been shown before the background service was there to say how a new project stands.
            _ = RefreshTray();
        }
        catch (HostClient.HostError e) { strip.ShowLost(e.Message); }
    }

    async Task OpenInHost(string path)
    {
        if (!Host.Connected) return;
        hostRevision = null;
        if (await Ask("openProject", new { map = path, repo = repoPath }) && path == mapPath)
            hostRevision = Host.Get<ProjectState>("project")?.Revision;
        await ReadRecent();
    }

    public async Task<bool> Ask(string method, object? parameters = null)
    {
        try { await Host.CallAsync(method, parameters); return true; }
        catch (HostClient.HostError e) { ShowMessage(e.Message, error: true); return false; }
    }

    async Task Quietly(string method, object? parameters = null)
    {
        try { await Host.CallAsync(method, parameters); } catch (HostClient.HostError) { }
    }

    void OnHostState(string scope)
    {
        if (scope is "task" or "tasks" or "project" or "extensions" or "review" or "todos") guide.UpdateActions();
        switch (scope)
        {
            case "project":
                strip.Refresh();
                _ = RefreshTray();
                var project = Host.Get<ProjectState>("project");
                if (Data is { } map && map.SetDisplayRoles(project))
                {
                    graph.Refresh();
                    flow.SetData(map);
                    RequirementMarks();
                }
                team.Refresh();
                DrillForMap(project?.Map);
                ShowMapEmpty();
                ShowDraft();
                // The host saw the map change on disk. The first value only says what was opened.
                if (hostRevision != null && project != null && project.Revision != hostRevision) reloadTimer.Restart();
                if (hostRevision != null && project != null) hostRevision = project.Revision;
                // Another map, checkout or revision gets its activity read again, so 待你决定 matches what is open. Closing the
                // project forgets what was shared, so reopening the same map shares again.
                var shared = project == null ? null : $"{project.Map}|{project.Repo}|{project.Revision}";
                if (shared != sharedRevision)
                {
                    // What another project has waiting is not news about this one.
                    if (shared?.Split('|')[0] != sharedRevision?.Split('|')[0]) { decisionsSeen = null; notified.Clear(); decisionsListed = null; }
                    sharedRevision = shared;
                    lastActivity = null;
                    if (project != null) activityTimer.Restart();
                }
                WatchActivity();
                details.Rebuild();
                ShowDecisions();
                break;
            case "workspace": ShowWorkspace(); break;
            case "extensions": ApplyExtensions(); break;
            case "team": team.Refresh(); break;
            case "repoGroup": RepoGroupChanged(); break;
            case "systemMap": SystemMapChanged(); break;
            case "assembly": AssemblyChanged(); break;
            case "repo": ShowRepo(); break;
            case "drill": OnDrillState(); break;
            case "mapUpdate": ShowMapUpdate(); break;
            case "creating": strip.Refresh(); break;
            case "running":
                var running = Host.Get<RunningState>("running");
                strip.Refresh();
                graph.SetRunning(running?.Steps ?? []);
                tasks.Refresh();
                break;
            case "tasks":
                TaskNames.Update(Host.Get<TasksState>("tasks"));
                var cards = Host.Get<TasksState>("tasks")?.Cards;
                Badge(TaskBadge, cards?.Count(c => c.Group == "waiting") ?? 0);
                strip.Refresh();
                tasks.Refresh();
                todo.Refresh();
                details.ShowTasks();
                details.ShowRequirements();
                break;
            // Requirement states are drawn on the map and summed up under each plan in the conversation.
            case "requirements": details.ShowRequirements(); chat.Refresh(); RequirementMarks(); break;
            case "decisions": ShowDecisions(); tasks.Refresh(); break;
            case "task" or "taskInfo": tasks.Refresh(); break;
            case "todos":
                Badge(TodoBadge, Host.Get<TodoState>("todos")?.Items.Count ?? 0);
                todo.Refresh();
                ShowMapEmpty();
                UpdateCommands();
                break;
            case "review": todo.Refresh(); break;
            case "chat": chat.Refresh(); break;
            case "activity": activityDialog?.Refresh(); tasks.RefreshActivity(); break;
        }
    }

    /// <summary>After an extension was turned on or off: the navigation and title bar follow, and a page that went is left.</summary>
    void ApplyExtensions()
    {
        UpdateCommands();
        if (!Strict && view == "tasks") SetView("changes");
        if (!TeamEnabled && view == "team") SetView("changes");
        team.Refresh();
        todo.Refresh();
    }

    /// <summary>What is being changed: marks on the map and the flow, the count on the changes page, the page itself.</summary>
    void ShowWorkspace()
    {
        var w = Host.Get<WorkspaceState>("workspace");
        // What a pull just brought in is marked too, until the person has seen it on the changes page.
        var steps = (w?.Steps?.Keys ?? Enumerable.Empty<string>()).Union(w?.Pulled?.Steps?.Keys ?? Enumerable.Empty<string>()).ToList();
        graph.SetChanged(steps);
        flow.SetChanged(steps);
        Badge(ChangesBadge, w?.Files ?? 0);
        changes.Refresh();
        // Code arriving in a new project being put together moves the tray's count of landed steps.
        if (TrayShown && SamePath(mapPath, assemblyTarget)) _ = RefreshTray();
    }

    static void Badge(InfoBadge badge, int count)
    {
        badge.Value = count;
        badge.Visibility = count > 0 ? Visibility.Visible : Visibility.Collapsed;
    }

    void ShowRepo()
    {
        var repo = Host.Get<RepoState>("repo");
        RepoBtn.Visibility = repo == null || mapPath == null ? Visibility.Collapsed : Visibility.Visible;
        if (repo == null) return;
        var tone = Kit.Tone(repo.Tone, "").Style;
        RepoText.Style = tone;
        RepoText.Text = repo.Text;
        RepoIcon.Foreground = RepoText.Foreground;
        RepoIcon.Glyph = repo.Tone switch { "success" => "\uE73E", "warn" => "\uE7BA", "danger" => "\uE783", _ => "\uE946" };
        var when = repo.CheckedAt is { } at ? Tr.T("hostui-checked", ("fromUnixTimeMilliseconds", Tr.Clock(DateTimeOffset.FromUnixTimeMilliseconds(at).ToLocalTime()))) : Tr.T("hostui-not-checked-yet");
        ToolTipService.SetToolTip(RepoBtn, string.Join("\n", new[] { repo.Hint, when, Tr.T("hostui-click-check-again") }.Where(x => x.Length > 0)));
        AutomationProperties.SetName(RepoBtn, Tr.T("hostui-check-again", ("text", repo.Text)));
    }

    void OnRefreshRepo(object sender, RoutedEventArgs e) => _ = Ask("refreshRepo");

    // ------------------------------------------------------------------ activity read from disk

    /// <summary>
    /// Reads the activity again only when its files change, when the window comes back to the front, or when the map reloads.
    /// Nothing polls, so an idle window uses no processor time.
    /// </summary>
    void WatchActivity()
    {
        // The host says where activity is kept, so the window can never watch a different place from the one agents write to.
        var root = Host.Get<ProjectState>("project")?.ActivityRoot;
        if (string.IsNullOrEmpty(root) || activityWatch?.Path == root) return;
        activityWatch?.Dispose();
        try
        {
            Directory.CreateDirectory(root);
            activityWatch = new FileSystemWatcher(root)
            {
                IncludeSubdirectories = true, EnableRaisingEvents = true,
                NotifyFilter = NotifyFilters.LastWrite | NotifyFilters.Size | NotifyFilters.FileName,
            };
            void Again() => DispatcherQueue.TryEnqueue(() => App.Guard(() => activityTimer.Restart()));
            activityWatch.Changed += (_, _) => Again();
            activityWatch.Created += (_, _) => Again();
            activityWatch.Renamed += (_, _) => Again();
            activityWatch.Error += (_, _) => Again();
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or ArgumentException)
        {
            activityWatch = null;
            ShowMessage(Tr.T("hostui-can-t-watch-agent", ("message", e.Message)), error: true);
        }
    }

    string? lastActivity, sharedRevision;

    async Task ReadActivity()
    {
        if (Data is not { } map) return;
        overlayRead?.Cancel();
        var read = overlayRead = new CancellationTokenSource();
        try
        {
            var json = await Task.Run(() => Engine.RunAsync(map.MapPath, ["--repo", map.Repo, "overlay"], read.Token));
            if (read.IsCancellationRequested || !ReferenceEquals(Data, map) || json == lastActivity) return;
            map.Overlay.Update(JsonSerializer.Deserialize<ActivitySnapshot>(json, MapData.JsonOptions)!);
            lastActivity = json;
            ShareActivity(map, json);
        }
        catch (OperationCanceledException) { }
        catch (Exception e) when (e is Engine.LoadError or IOException or JsonException)
        {
            if (lastActivity != e.Message) ShowMessage(e.Message, error: true);
            lastActivity = e.Message;
        }
    }

    /// <summary>
    /// The questions and map proposals the window has just read also feed 待你决定. The host checks that the reading belongs to the
    /// open map and checkout; a late or mismatched one is refused quietly and the next reading replaces it.
    /// </summary>
    void ShareActivity(MapData map, string json)
    {
        if (!ReferenceEquals(Data, map) || Host.Get<ProjectState>("project") is not { } project || !Host.Connected) return;
        // Only a reading of the map and checkout the host has open is passed on, and it says which checkout it read.
        if (!SamePath(map.MapPath, project.Map) || !SamePath(map.Repo, project.Repo)) return;
        JsonElement overlay;
        try { overlay = JsonSerializer.Deserialize<JsonElement>(json); }
        catch (JsonException) { return; }
        _ = Quietly("setDecisionEvidence", new { revision = project.Revision, repo = project.Repo, overlay });
    }

    /// <summary>The host gives Windows' verbatim form (\\?\D:\…); the window keeps the ordinary one. Both name the same place.</summary>
    internal static bool SamePath(string? a, string? b)
    {
        static string Plain(string p)
        {
            if (p.StartsWith(@"\\?\UNC\", StringComparison.OrdinalIgnoreCase)) p = @"\\" + p[8..];
            else if (p.StartsWith(@"\\?\", StringComparison.Ordinal)) p = p[4..];
            return Path.GetFullPath(p).TrimEnd('\\', '/');
        }
        if (string.IsNullOrEmpty(a) || string.IsNullOrEmpty(b)) return false;
        try { return string.Equals(Plain(a), Plain(b), StringComparison.OrdinalIgnoreCase); }
        catch (Exception e) when (e is ArgumentException or NotSupportedException or PathTooLongException) { return false; }
    }

    // ------------------------------------------------------------------ to-do list

    public async Task<bool> AddBaskets(IReadOnlyList<Basket> items)
    {
        if (!await Ask("addBaskets", new { items = JsonSerializer.SerializeToElement(items, MapData.JsonOptions) })) return false;
        ShowMessage(Tr.T("hostui-added-do-list-in", ("host", Host.Get<TodoState>("todos")?.Items.Count ?? 0)));
        return true;
    }

    public async Task AddToTodo()
    {
        if (Data == null || sel.Count == 0) return;
        var note = State.Note;
        var basket = new Basket { Ids = sel.ToList(), Action = State.Action, Goals = State.Goals.ToList(), Note = note };
        // The note is cleared only once it is safely in the list, and only if nothing was typed meanwhile.
        if (!await AddBaskets(new[] { basket }) || State.Note != note) return;
        State.Note = "";
        details.SyncComposer();
        SaveState();
    }

    // ------------------------------------------------------------------ pages and right pane

    public void GoTo(string page) => SetView(page);

    public async void OpenTask(string id)
    {
        SetView("tasks");
        if (Host.Get<TaskState>("task")?.Id != id) await Ask("openTask", new { id });
    }

    public bool HasChatDraft => chat.HasDraft;

    public async void OpenChat(string? mode = null)
    {
        OpenPane(ChatTab);
        if (mode != null && Host.Get<ChatState>("chat")?.Mode != mode && !await Ask("setChat", new { mode })) return;
        chat.FocusInput();
    }

    /// <summary>
    /// A conversation about exactly what is selected. A question keeps the current conversation. A requirement starts its own:
    /// one conversation holds one requirement and its versions, so one that already has a proposal is set aside first. It stays
    /// in the history.
    /// </summary>
    public async Task AskAbout(string mode)
    {
        if (askingAbout || Data == null || sel.Count == 0 || Host.Get<ChatState>("chat") is not { } current) return;
        // A reply being written keeps its conversation as it is: nothing about the page, mode or context changes under it.
        if (current.Live != null)
        {
            ShowMessage(Tr.T("hostui-reply-being-written-ask"));
            OpenChat();
            return;
        }
        askingAbout = true;
        try
        {
            var ids = sel.ToList();
            if (!await Ask("chatPage", new { page = 0 }) || !await Ask("setChat", new { mode })) return;
            var chat = Host.Get<ChatState>("chat");
            if (chat == null) return;
            if (mode == "Business" && chat.Turns.Any(t => t.Mode == "Business" && t.Current))
            {
                if (!await Ask("newChat") || !await Ask("setChat", new { mode })) return;
                chat = Host.Get<ChatState>("chat");
                if (chat == null) return;
            }
            foreach (var step in chat.Steps.Where(s => !ids.Contains(s)).ToList())
                if (!await Ask("chatContext", new { removeStep = step })) return;
            foreach (var id in ids.Where(i => !chat.Steps.Contains(i)).ToList())
                if (!await Ask("chatContext", new { addStep = id })) return;
            OpenChat(mode);
        }
        finally { askingAbout = false; }
    }

    bool askingAbout;

    public void ShowDetails()
    {
        if (PaneHost.Visibility != Visibility.Visible) OpenPane(DetailsTab);
    }

    void OpenPane(SelectorBarItem tab)
    {
        PaneTabs.SelectedItem = tab;
        SetPaneOpen(true);
    }

    void SetPaneOpen(bool on)
    {
        if (paneOverlay) overlayOpen = on;
        else if (OnMap) State.Details = on;
        else paneOnWork = on;
        var was = PaneHost.Visibility == Visibility.Visible;
        LayoutPane();
        if (on && !was)
        {
            if (PaneTabs.SelectedItem == ChatTab) chat.OnPaneShown();
            Moves.Enter(PaneHost, x: 32, milliseconds: 220);
        }
        SaveStateLater();
    }

    void LayoutPane()
    {
        var room = ContentArea.ActualWidth;
        if (room <= 0) return;
        var width = State.PaneWidth;
        Splitter.Set(width);
        var overlay = room < width + 480;
        // A pane that would cover the content opens only when asked for.
        if (overlay && !paneOverlay) overlayOpen = false;
        paneOverlay = overlay;
        var open = EmptyHost.Visibility != Visibility.Visible && (overlay ? overlayOpen : OnMap ? State.Details : paneOnWork);
        var docked = open && !overlay;
        PaneHost.Visibility = open ? Visibility.Visible : Visibility.Collapsed;
        Splitter.Visibility = docked ? Visibility.Visible : Visibility.Collapsed;
        PaneColumn.Width = new GridLength(docked ? width : 0);
        Grid.SetColumn(PaneHost, overlay ? 0 : 2);
        Grid.SetColumnSpan(PaneHost, overlay ? 3 : 1);
        PaneHost.HorizontalAlignment = overlay ? HorizontalAlignment.Right : HorizontalAlignment.Stretch;
        PaneHost.Width = overlay ? Math.Min(width, room - 24) : double.NaN;
        Canvas.SetZIndex(PaneHost, overlay ? 10 : 0);
        PaneBack.Style = Res.Style(overlay ? "PaneOverlayStyle" : "PaneStyle");
        PaneToggle.IsChecked = open;
    }

    void OnContentSize(object sender, SizeChangedEventArgs e)
    {
        LayoutPane();
        if (decisionsFlyout.IsOpen) FitDecisions();
        // Narrow windows keep the button and drop its label; its name is still read out.
        BusinessText.Visibility = Root.ActualWidth < 980 ? Visibility.Collapsed : Visibility.Visible;
        ProjectBtn.MaxWidth = Root.ActualWidth < 980 ? 140 : 240;
    }

    void OnSplitter(double width, bool done)
    {
        State.PaneWidth = width;
        PaneColumn.Width = new GridLength(width);
        if (done) SaveStateLater();
    }

    void OnTogglePane(object sender, RoutedEventArgs e) => SetPaneOpen(PaneHost.Visibility != Visibility.Visible);
    void OnClosePane(object sender, RoutedEventArgs e) => SetPaneOpen(false);

    void OnPaneTab(SelectorBar sender, SelectorBarSelectionChangedEventArgs args)
    {
        var showChat = sender.SelectedItem == ChatTab;
        details.Visibility = showChat ? Visibility.Collapsed : Visibility.Visible;
        chat.Visibility = showChat ? Visibility.Visible : Visibility.Collapsed;
        if (showChat) chat.OnPaneShown();
        Moves.Enter(showChat ? chat : details, x: showChat ? 16 : -16, milliseconds: 167);
    }

    void OnOpenBusiness(object sender, RoutedEventArgs e) => OpenChat("Business");

    // ------------------------------------------------------------------ waiting on the person

    // One list, rebuilt only when what it says changed, so a person moving through it with the keyboard keeps their place.
    // It opens centred under its button, so it reads as coming from there.
    readonly Flyout decisionsFlyout = new() { Placement = Microsoft.UI.Xaml.Controls.Primitives.FlyoutPlacementMode.Bottom };
    string? decisionsKey;
    HashSet<string>? decisionsListed;

    void ShowDecisions()
    {
        var items = Host.Get<DecisionsState>("decisions")?.Items ?? [];
        DecisionsBtn.Visibility = Host.Get<ProjectState>("project") != null ? Visibility.Visible : Visibility.Collapsed;
        Badge(DecisionsBadge, items.Count);
        AutomationProperties.SetName(DecisionsBtn, Tr.T("title-decisions-count", ("count", items.Count)));
        if (Host.Get<ProjectState>("project") != null) DecisionsChanged(items);
        if (DecisionsBtn.Visibility != Visibility.Visible) decisionsFlyout.Hide();
        // Step titles come from the map, so a reloaded map renames them.
        var key = Tr.Current + "|" + DecisionsList.Version(items) + "|" + Data?.MapPath + "|" + System.Runtime.CompilerServices.RuntimeHelpers.GetHashCode(Data);
        if (key == decisionsKey) return;
        decisionsKey = key;
        // Items the list did not have last time light up once; the first list of a project lights nothing.
        var fresh = decisionsListed == null ? null : items.Select(i => i.Key).Where(k => !decisionsListed.Contains(k)).ToHashSet();
        decisionsListed = items.Select(i => i.Key).ToHashSet();
        decisionsFlyout.Content = new Border
        {
            Width = 380,
            Child = items.Count == 0
                ? Kit.Empty("\uE7E7", Tr.T("hostui-nothing-waiting-for-you"), Tr.T("hostui-when-something-needs-your"), compact: true)
                : DecisionsList.Popup(this, items, decisionsFlyout.Hide, fresh),
        };
        if (decisionsFlyout.IsOpen) FitDecisions();
    }

    void FitDecisions()
    {
        // The anchor is in the top row. Include the presenter's padding and the window's bottom margin.
        if (decisionsFlyout.Content is Border content && Root.XamlRoot != null)
        {
            var bottom = DecisionsBtn.TransformToVisual(Root).TransformPoint(new Windows.Foundation.Point(0, DecisionsBtn.ActualHeight)).Y;
            content.MaxHeight = Math.Max(1, Root.ActualHeight - bottom - 48);
        }
    }

    void OnDecisions(object sender, RoutedEventArgs e)
    {
        if (decisionsFlyout.IsOpen || DecisionsBtn.Visibility != Visibility.Visible) { decisionsFlyout.Hide(); return; }
        ShowDecisions();
        decisionsFlyout.ShowAt(DecisionsBtn);
    }

    public void OpenDecision(DecisionItem item)
    {
        var target = item.Target;
        switch (target.Page)
        {
            case "tasks" when target.Task != null:
                OpenTask(target.Task);
                if (target.Stage != null) tasks.PickStage(target.Task, target.Stage);
                break;
            case "activity" when Data is { } map && item.Steps.Any(map.Has):
                // Questions and map proposals are answered on their step, which the details pane shows one at a time.
                var step = item.Steps.First(map.Has);
                SetView(State.View is "graph" or "flow" or "modules" ? State.View : "graph");
                Select(new[] { step });
                Reveal(step);
                OpenPane(DetailsTab);
                details.OpenTag("asks");
                break;
            case "activity":
                OnActivity(DecisionsBtn, new RoutedEventArgs());
                break;
            case "chat":
                OpenChat("Business");
                break;
            case "todo":
                GoTo("todo");
                break;
            default:
                GoTo("tasks");
                break;
        }
    }

    // ------------------------------------------------------------------ dialogs

    public async Task<ContentDialogResult> ShowDialog(ContentDialog dialog)
    {
        // Windows allows one dialog at a time. A second request is dropped instead of appearing later, out of context.
        if (!await dialogs.WaitAsync(0)) return ContentDialogResult.None;
        try
        {
            dialog.XamlRoot = Root.XamlRoot;
            dialog.RequestedTheme = Root.ActualTheme;
            dialog.Language = Kit.Language;
            dialog.FlowDirection = Tr.Direction;
            dialog.FontFamily = (FontFamily)Application.Current.Resources["UiFont"];
            return await dialog.ShowAsync();
        }
        finally { dialogs.Release(); }
    }

    public async Task<bool> Confirm(string title, string text, string action) =>
        await ShowDialog(new ContentDialog
        {
            Title = title, Content = Res.Text(text), PrimaryButtonText = action, CloseButtonText = Tr.T("group-cancel"),
            DefaultButton = ContentDialogButton.Close,
        }) == ContentDialogResult.Primary;

    ActivityPanel? activityDialog;

    async void OnActivity(object sender, RoutedEventArgs e)
    {
        if (!await Ask("openActivity", new { task = false })) return;
        activityDialog = new ActivityPanel(this);
        activityDialog.Refresh();
        await ShowDialog(new ContentDialog
        {
            Title = Tr.T("menu-activity"), CloseButtonText = Tr.T("library-close"),
            Content = new Border { Width = 480, Child = Kit.Scroll(activityDialog, new Thickness(0, 0, 12, 0)) },
        });
        activityDialog = null;
        await Quietly("closeActivity");
    }

    async void OnRoles(object sender, RoutedEventArgs e) => await RolesDialog.ShowAsync(this);
    async void OnAgents(object sender, RoutedEventArgs e) => await AgentsDialog.ShowAsync(this);

    async void OnClosing(AppWindow sender, AppWindowClosingEventArgs e)
    {
        var running = Host.Connected ? Host.Get<RunningState>("running")?.Tasks ?? [] : [];
        var replying = Host.Connected && Host.Get<ChatState>("chat")?.Live != null;
        var creating = Host.Get<CreatingState>("creating");
        var drafting = draftAside && Host.Connected &&
            (pendingDraftName != null || creating is { State: "reading" or "stopping" });
        if (closeConfirmed || options.Shot != null || (running.Count == 0 && !replying && !drafting)) return;
        e.Cancel = true;
        var what = running.Count > 0 ? Tr.T("hostui-still-running", ("count", running.Count)) : Tr.T("hostui-reply-still-being-written");
        var body = Tr.T("hostui-closing-stops-agents-first");
        if (drafting)
        {
            var draft = Tr.T("hostui-draft-still-running", ("name", pendingDraftName ?? creating?.Name));
            what = running.Count > 0 || replying ? string.Join(Tr.T("list-sep"), what, draft) : draft;
            body = (running.Count > 0 || replying ? body + "\n" : "") + Tr.T("hostui-closing-stops-draft");
        }
        if (!await Confirm(Tr.T("hostui-close-anyway", ("what", what)), body, Tr.T("hostui-stop-close"))) return;
        closeConfirmed = true;
        Close();
    }
}
