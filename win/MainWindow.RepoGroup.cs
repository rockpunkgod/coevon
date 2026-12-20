using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Windows.ApplicationModel.DataTransfer;
using Windows.Storage;
using Windows.Storage.Pickers;
using WinRT.Interop;

namespace ArchMap;

/// <summary>
/// The repo group in the window: switching between its repositories from the project menu (or Ctrl+Shift+1 … 9), adding
/// folders by dragging them in, and a dialog to add, clone, check for updates and pull. The host does the Git work in the
/// background; opening a repository is the window's usual way of opening a map, so each keeps its page and selection.
/// </summary>
public sealed partial class MainWindow
{
    RepoGroupState? Group => Host.Get<RepoGroupState>("repoGroup");
    // The maps opened in this window, in order, for Alt+← and Alt+→; walking them does not add to them.
    readonly List<(string Map, string? Repo)> trail = [];
    int trailAt = -1;
    bool walkingTrail;

    void Trail(string map, string? repo)
    {
        if (trailAt >= 0 && string.Equals(trail[trailAt].Map, map, StringComparison.OrdinalIgnoreCase)) return;
        trail.RemoveRange(trailAt + 1, trail.Count - trailAt - 1);
        trail.Add((map, repo));
        if (trail.Count > 50) trail.RemoveAt(0);
        trailAt = trail.Count - 1;
    }

    bool WalkTrail(int step)
    {
        var next = trailAt + step;
        if (next < 0 || next >= trail.Count) return false;
        trailAt = next;
        var (map, repo) = trail[next];
        walkingTrail = true;
        _ = WalkTo(map, repo);
        return true;
    }

    async Task WalkTo(string map, string? repo)
    {
        try { await OpenMap(map, repo); }
        finally { walkingTrail = false; }
    }
    StackPanel? groupRows;
    string? groupProblem;

    void InitRepoGroup()
    {
        Root.AllowDrop = true;
        Root.DragOver += (_, e) =>
        {
            if (!e.DataView.Contains(StandardDataFormats.StorageItems)) return;
            e.AcceptedOperation = DataPackageOperation.Link;
            e.DragUIOverride.Caption = Tr.T("group-drop");
        };
        Root.Drop += async (_, e) =>
        {
            if (!e.DataView.Contains(StandardDataFormats.StorageItems)) return;
            var folders = (await e.DataView.GetStorageItemsAsync()).OfType<StorageFolder>().Select(f => f.Path).ToList();
            if (folders.Count > 0) await AddRepoFolders(folders);
        };
    }

    /// <summary>What a repository is doing or how it stands, in a few words.</summary>
    static string RepoStatus(RepoItem r)
    {
        if (r.Busy is { } busy) return Tr.T(busy switch { "cloning" => "group-cloning", "checking" => "group-checking", _ => "group-pulling" });
        if (!r.Here) return Tr.T("group-not-here");
        var bits = new List<string>();
        if (r.Problem is { Length: > 0 } problem) bits.Add(problem);
        if (r.Dirty) bits.Add(Tr.T("group-dirty"));
        if (r.Behind > 0 && r.Ahead > 0) bits.Add(Tr.T("group-diverged"));
        else if (r.Behind > 0) bits.Add(Tr.T("group-behind", ("count", r.Behind)));
        if (r.Pulled != null) bits.Add(Tr.T("group-pulled"));
        if (r.Map == null) bits.Add(Tr.T("group-no-map"));
        return bits.Count > 0 ? string.Join(" · ", bits) : Tr.T("group-latest");
    }

    static SolidColorBrush RepoBrush(string color) => new(color switch
    {
        "blue" => Windows.UI.Color.FromArgb(255, 0x3B, 0x82, 0xF6), "green" => Windows.UI.Color.FromArgb(255, 0x22, 0xA0, 0x5A),
        "orange" => Windows.UI.Color.FromArgb(255, 0xF0, 0x8C, 0x1E), "purple" => Windows.UI.Color.FromArgb(255, 0x8B, 0x5C, 0xF6),
        "teal" => Windows.UI.Color.FromArgb(255, 0x14, 0xA0, 0xA0), "pink" => Windows.UI.Color.FromArgb(255, 0xE0, 0x4E, 0x8A),
        "brown" => Windows.UI.Color.FromArgb(255, 0x9A, 0x6A, 0x3A), _ => Windows.UI.Color.FromArgb(255, 0x80, 0x80, 0x80),
    });

    /// <summary>The group's repositories at the top of the project menu, then a way to manage the group.</summary>
    void FillRepoGroup()
    {
        var repos = Group?.Repos ?? [];
        if (repos.Count(r => r.Map != null) >= 2)
        {
            var system = new MenuFlyoutItem { Text = Tr.T("group-system"), Icon = new FontIcon { Glyph = "\uE9D2" } };
            ToolTipService.SetToolTip(system, Tr.T("group-system-tip"));
            system.Click += (_, _) => _ = OpenSystemMap();
            ProjectMenu.Items.Add(system);
        }
        for (var i = 0; i < repos.Count; i++)
        {
            var r = repos[i];
            var item = new MenuFlyoutItem
            {
                Text = r.Current ? Tr.T("group-current", ("name", r.Name)) : r.Name,
                Icon = new FontIcon { Glyph = "\uE91F", Foreground = RepoBrush(r.Color) },
                KeyboardAcceleratorTextOverride = i < 9 ? $"Ctrl+Shift+{i + 1}" : "",
            };
            ToolTipService.SetToolTip(item, RepoStatus(r));
            AutomationProperties.SetHelpText(item, RepoStatus(r));
            item.Click += (_, _) => _ = OpenRepo(r);
            ProjectMenu.Items.Add(item);
        }
        if (repos.Count > 0)
        {
            var find = new MenuFlyoutItem { Text = Tr.T("group-find"), Icon = new FontIcon { Glyph = "\uE721" }, KeyboardAcceleratorTextOverride = "Ctrl+Shift+F" };
            ToolTipService.SetToolTip(find, Tr.T("group-find-tip"));
            find.Click += (_, _) => _ = ShowLibrary();
            ProjectMenu.Items.Add(find);
        }
        var manage = new MenuFlyoutItem { Text = Tr.T(repos.Count > 0 ? "group-manage" : "group-start"), Icon = new FontIcon { Glyph = "\uE8F1" } };
        manage.Click += (_, _) => _ = ShowRepoGroup();
        ProjectMenu.Items.Add(manage);
        ProjectMenu.Items.Add(new MenuFlyoutSeparator());
    }

    /// <summary>Opens a repository of the group: its map if it has one, otherwise a first map drawn from its code.</summary>
    async Task OpenRepo(RepoItem r)
    {
        if (!r.Here || r.Repo == null) { ShowMessage(Tr.T("group-missing-here"), error: true); return; }
        if (r.Map != null) await OpenMap(r.Map, r.Repo);
        else await CreateMapGuarded(r.Repo);
    }

    /// <summary>Ctrl+Shift+1 … 9: the group's repositories in order.</summary>
    bool RepoShortcut(int index)
    {
        var repos = Group?.Repos ?? [];
        if (index >= repos.Count) return false;
        _ = OpenRepo(repos[index]);
        return true;
    }

    async Task AddRepoFolders(IReadOnlyList<string> folders)
    {
        try
        {
            var reply = await Host.CallAsync("addRepos", new { folders });
            var added = reply.GetProperty("added").EnumerateArray().Select(x => x.GetString() ?? "").ToList();
            var none = reply.GetProperty("none").EnumerateArray().Select(x => x.GetString() ?? "").ToList();
            ShowMessage(added.Count > 0
                ? Tr.T("group-added", ("names", string.Join(Tr.T("list-sep"), added))) + (none.Count > 0 ? Tr.T("group-no-git", ("names", string.Join(Tr.T("list-sep"), none))) : "")
                : none.Count > 0 ? Tr.T("group-no-git", ("names", string.Join(Tr.T("list-sep"), none))) : Tr.T("group-already"),
                error: added.Count == 0 && none.Count > 0);
        }
        catch (HostClient.HostError e) { ShowMessage(e.Message, error: true); }
    }

    /// <summary>The group: add folders, clone from a Git address, check for updates, pull; each repository's state.</summary>
    async Task ShowRepoGroup()
    {
        groupRows = new StackPanel { Spacing = 8 };
        var add = Kit.Secondary("\uE8F4", Tr.T("group-add-folder"), async () =>
        {
            if (await PickRepoAsync() is { Length: > 0 } folder) await AddRepoFolders(new[] { folder });
        }, Tr.T("group-add-folder-tip"));
        var clone = Kit.Secondary("\uE896", Tr.T("group-clone"), () => _ = CloneRepoAsync(), Tr.T("group-clone-tip"));
        var check = Kit.Secondary("\uE895", Tr.T("group-check"), () => _ = Ask("checkUpdates"), Tr.T("group-check-tip"));
        var pullAll = Kit.Secondary("\uE896", Tr.T("group-pull-all"), () => _ = Ask("pullRepos", new { names = Array.Empty<string>() }),
            Tr.T("group-pull-all-tip"));
        var hourly = new CheckBox { Content = Tr.T("group-hourly"), IsChecked = Host.Get<RepoGroupState>("repoGroup")?.CheckHourly == true };
        ToolTipService.SetToolTip(hourly, Tr.T("group-hourly-tip"));
        // Checked and Unchecked, not Click: a screen reader toggles it without clicking.
        hourly.Checked += (_, _) => _ = Ask("setHourlyCheck", new { on = true });
        hourly.Unchecked += (_, _) => _ = Ask("setHourlyCheck", new { on = false });
        var save = Kit.Ghost("\uE74E", Tr.T("group-save"), () => _ = ExportGroupAsync(), Tr.T("group-save-tip"));
        var load = Kit.Ghost("\uE8E5", Tr.T("group-load"), () => _ = ImportGroupAsync(), Tr.T("group-load-tip"));
        FillGroupRows();
        var dialog = new ContentDialog
        {
            Title = Tr.T("group-title"), CloseButtonText = Tr.T("group-close"), DefaultButton = ContentDialogButton.Close,
            Content = new ScrollViewer
            {
                MaxHeight = 520,
                Content = Kit.Column(16,
                    Kit.Hint(Tr.T("group-said")),
                    Kit.Wrap(add, clone, check, pullAll, hourly), groupRows, Kit.Wrap(save, load)),
            },
        };
        await ShowDialog(dialog);
        groupRows = null;
    }

    void FillGroupRows()
    {
        if (groupRows == null) return;
        groupRows.Children.Clear();
        var repos = Group?.Repos ?? [];
        if (repos.Count == 0)
        {
            groupRows.Children.Add(Kit.Hint(Tr.T("group-empty")));
            return;
        }
        foreach (var r in repos)
        {
            var dot = new FontIcon { Glyph = "\uE91F", FontSize = 10, Foreground = RepoBrush(r.Color), VerticalAlignment = VerticalAlignment.Center };
            var text = Kit.Column(2, Kit.Strong(Tr.T(r.Current ? "group-row-current" : "group-row", ("name", r.Name), ("short", r.Short)), wrap: false), Kit.Hint(RepoStatus(r)));
            var open = Kit.Ghost(null, Tr.T("group-open"), () => _ = OpenRepo(r), Tr.T("group-open-tip"));
            var pull = Kit.Ghost(null, Tr.T("group-pull"), () => _ = Ask("pullRepos", new { names = new[] { r.Name } }), Tr.T("group-pull-tip"));
            pull.IsEnabled = r.Here && r.Busy == null && r.Behind > 0;
            var fetch = Kit.Ghost(null, Tr.T("group-fetch"), async () =>
            {
                if (await PickRepoAsync() is { Length: > 0 } folder) await Ask("cloneMissing", new { name = r.Name, folder });
            }, Tr.T("group-fetch-tip"));
            fetch.Visibility = !r.Here && r.Url != null && r.Busy == null ? Visibility.Visible : Visibility.Collapsed;
            AutomationProperties.SetName(fetch, Tr.T("group-fetch-name", ("name", r.Name)));
            var remove = Kit.Ghost(null, Tr.T("group-remove"), async () =>
            {
                if (await Confirm(Tr.T("group-remove-ask", ("name", r.Name)), Tr.T("group-remove-said"), Tr.T("group-remove")))
                    await Ask("removeRepo", new { name = r.Name });
            }, Tr.T("group-remove-tip"));
            AutomationProperties.SetName(open, Tr.T("group-open-name", ("name", r.Name)));
            AutomationProperties.SetName(pull, Tr.T("group-pull-name", ("name", r.Name)));
            AutomationProperties.SetName(remove, Tr.T("group-remove-name", ("name", r.Name)));
            // A very large repository: its map only, its code not read, so it costs little memory.
            var mapOnly = new CheckBox { Content = Tr.T("group-map-only"), IsChecked = r.MapOnly, MinWidth = 0 };
            AutomationProperties.SetName(mapOnly, Tr.T("group-map-only-name", ("name", r.Name)));
            ToolTipService.SetToolTip(mapOnly, Tr.T("group-map-only-tip"));
            mapOnly.Checked += (_, _) => _ = Ask("setMapOnly", new { name = r.Name, on = true });
            mapOnly.Unchecked += (_, _) => _ = Ask("setMapOnly", new { name = r.Name, on = false });
            groupRows.Children.Add(Kit.Split(Kit.Row(8, dot, text), Kit.Row(4, r.Here ? mapOnly : null, fetch, open, pull, remove)));
        }
    }

    async Task CloneRepoAsync()
    {
        var url = new TextBox { PlaceholderText = Tr.T("group-url-placeholder"), MinWidth = 380 };
        AutomationProperties.SetName(url, Tr.T("group-url"));
        var branch = new TextBox { PlaceholderText = Tr.T("group-branch-placeholder") };
        AutomationProperties.SetName(branch, Tr.T("group-branch"));
        var ask = new ContentDialog
        {
            Title = Tr.T("group-clone-title"), PrimaryButtonText = Tr.T("group-clone-where"), CloseButtonText = Tr.T("group-cancel"), DefaultButton = ContentDialogButton.Primary,
            Content = Kit.Column(8, Kit.Hint(Tr.T("group-clone-said")), url, branch),
        };
        if (await ShowDialog(ask) != ContentDialogResult.Primary || url.Text.Trim().Length == 0) return;
        if (await PickRepoAsync() is not { Length: > 0 } folder) return;
        try
        {
            var reply = await Host.CallAsync("cloneRepo", new { url = url.Text.Trim(), folder, branch = branch.Text.Trim().Length > 0 ? branch.Text.Trim() : null });
            ShowMessage(Tr.T("group-cloning-said", ("name", reply.GetProperty("name").GetString() ?? "")));
        }
        catch (HostClient.HostError e) { ShowMessage(e.Message, error: true); }
    }

    async Task ExportGroupAsync()
    {
        string? path;
        if (Environment.GetEnvironmentVariable("ARCHMAP_TEST_SAVE_FILE") is { Length: > 0 } chosen) path = chosen;
        else
        {
            var picker = new FileSavePicker { SuggestedStartLocation = PickerLocationId.DocumentsLibrary, SuggestedFileName = Tr.T("group-file-name") };
            picker.FileTypeChoices.Add(Tr.T("group-title"), new List<string> { ".json" });
            InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
            path = (await picker.PickSaveFileAsync())?.Path;
        }
        if (path is { Length: > 0 } && await Ask("exportGroup", new { path }))
            ShowMessage(Tr.T("group-saved"));
    }

    async Task ImportGroupAsync()
    {
        string? path;
        if (Environment.GetEnvironmentVariable("ARCHMAP_TEST_OPEN_FILE") is { Length: > 0 } chosen) path = chosen;
        else
        {
            var picker = new FileOpenPicker { SuggestedStartLocation = PickerLocationId.DocumentsLibrary };
            picker.FileTypeFilter.Add(".json");
            InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
            path = (await picker.PickSingleFileAsync())?.Path;
        }
        if (path is not { Length: > 0 }) return;
        try
        {
            var reply = await Host.CallAsync("importGroup", new { path });
            var missing = reply.GetProperty("missing").EnumerateArray().Select(x => x.GetString() ?? "").ToList();
            ShowMessage(missing.Count > 0 ? Tr.T("group-still-missing", ("names", string.Join(Tr.T("list-sep"), missing))) : Tr.T("group-all-here"));
        }
        catch (HostClient.HostError e) { ShowMessage(e.Message, error: true); }
    }

    bool systemAsked;

    /// <summary>Asks the host for the system map; it opens when it is made (seconds: every repository's code is scanned).</summary>
    async Task OpenSystemMap()
    {
        systemAsked = true;
        if (await Ask("systemMap")) ShowMessage(Tr.T("group-drawing"));
        else systemAsked = false;
    }

    /// <summary>The system map is made: opened, with what was found.</summary>
    void SystemMapChanged()
    {
        var made = Host.Get<SystemMapState>("systemMap");
        if (!systemAsked || made == null || made.State == "building") return;
        systemAsked = false;
        if (made.State != "ready" || made.Map == null) { ShowMessage(made.Problem ?? Tr.T("group-not-drawn"), error: true); return; }
        _ = OpenMap(made.Map);
        ShowMessage(Tr.T("group-drawn", ("repos", made.Repos), ("links", made.Links)) + (made.Maybe > 0 ? Tr.T("group-drawn-maybe", ("count", made.Maybe)) : "")
            + (made.Lost > 0 ? Tr.T("group-drawn-lost", ("count", made.Lost)) : "")
            + (made.MapOnly is { Count: > 0 } unread ? Tr.T("group-drawn-unread", ("names", string.Join(Tr.T("list-sep"), unread))) : "") + Tr.T("group-drawn-end"));
    }

    /// <summary>The group changed: the dialog's rows follow, and a failed clone says why once.</summary>
    void RepoGroupChanged()
    {
        FillGroupRows();
        var problem = Group?.Problem;
        if (problem != null && problem != groupProblem) ShowMessage(problem, error: true);
        groupProblem = problem;
    }
}
