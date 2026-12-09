using ArchMap.Model;
using ArchMap.Ui;
using ArchMap.Views;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Windows.Storage.Pickers;
using WinRT.Interop;

namespace ArchMap;

/// <summary>
/// How a project without a map gets one, and how a map that no longer matches its code gets fixed, without leaving the window.
/// The host writes only a draft into the program's own data folder; the steps come from an Agent through the usual to-do,
/// review and merge, so nothing takes effect before the person has seen it.
/// </summary>
public sealed partial class MainWindow
{
    string? mapEmptyKey;

    bool creatingMap;

    void OnCreateMap(object sender, RoutedEventArgs e) => StartCreateMap();

    /// <summary>One map is built at a time; anything unexpected is reported like any other window error.</summary>
    void StartCreateMap() => _ = CreateMapGuarded();

    async Task CreateMapGuarded()
    {
        if (creatingMap) return;
        creatingMap = true;
        try { await CreateMapAsync(); }
        catch (Exception e) { App.Problem(e); }
        finally { creatingMap = false; }
    }

    /// <summary>The folder a map is drawn for. Window tests name it, since they cannot drive the system dialog.</summary>
    async Task<string?> PickRepoAsync()
    {
        if (Environment.GetEnvironmentVariable("ARCHMAP_TEST_PICK_FOLDER") is { Length: > 0 } chosen) return chosen;
        var picker = new FolderPicker { SuggestedStartLocation = PickerLocationId.DocumentsLibrary };
        picker.FileTypeFilter.Add("*");
        InitializeWithWindow.Initialize(picker, WindowNative.GetWindowHandle(this));
        return (await picker.PickSingleFolderAsync())?.Path;
    }

    /// <summary>Drafts the open map from its code when it has no steps yet: the same reading as a new project's first map,
    /// saved over the empty map. Nothing is written into the repository.</summary>
    void DraftFromCode()
    {
        if (Host.Get<ProjectState>("project")?.Repo is { Length: > 0 } repo) _ = CreateMapAsync(repo, redraw: true);
    }

    /// <summary>
    /// Picks a code folder and gives it a first map from its code, with no model: the host reads the code and composes the
    /// map in the background (seconds, minutes on a project with large libraries), then the map opens with a note that
    /// nobody has looked at it yet. A folder Coevon already keeps a map for gets that map back. The dialog shows the two
    /// steps as they happen, which part of the reading is under way and for how long, and says the steps to a screen
    /// reader too; it waits as long as the reading goes on and can't be closed meanwhile, only stopped, and stopping is
    /// confirmed by the host. When the code gives nothing to draw, the map has no steps yet and says why, and an agent
    /// can still draw it. When the reading fails in a way that may pass, nothing is kept, the project that was open
    /// stays open, and the dialog offers to read again.
    /// </summary>
    async Task CreateMapAsync(string? chosen = null, bool redraw = false)
    {
        if ((chosen ?? await PickRepoAsync()) is not { Length: > 0 } repo) return;
        var inside = Path.Combine(repo, "docs", "arch-map.json");
        if (!redraw && File.Exists(inside))
        {
            await OpenMap(repo);
            // A map that did not load says why on the page itself; that reason is not covered with a vaguer one.
            if (Opened(inside)) ShowMessage(Tr.T("entry-repository-already-has-map"));
            return;
        }
        string[] names = [Tr.T("entry-read-code-draft-map"), Tr.T("entry-open-map")];
        var rows = names.Select(n => new MapStep(n)).ToArray();
        var result = Kit.Hint("");
        AutomationLive(result);
        // Which part of the reading is under way and for how long; the time is not read out, only a new part is.
        var progress = Kit.Hint("");
        var folder = Path.GetFileName(repo.TrimEnd('\\', '/'));
        var running = true;
        var stopping = false;
        var stopped = false;
        var again = false;
        long asked = 0;
        var dialog = new ContentDialog
        {
            Title = Tr.T("entry-make-map-for-repository"), CloseButtonText = Tr.T("chat-stop"), DefaultButton = ContentDialogButton.None, IsPrimaryButtonEnabled = false,
            Content = Kit.Column(12,
                Kit.Hint(folder.Length > 0 ? Tr.T("entry-repository-reads-code-only", ("repo", folder)) : Tr.T("menu-open-project-tip")),
                Kit.Column(8, rows.Select(r => (UIElement)r.Row).ToArray()), progress, result),
        };
        dialog.Closing += (_, args) => { if (running) args.Cancel = true; };
        // While the code is read the person can stop it. The host confirms when it has stopped; until then the dialog
        // says it is stopping. Nothing is saved or opened.
        dialog.CloseButtonClick += (sender, args) =>
        {
            if (!running) return;
            args.Cancel = true;
            if (stopping) return;
            stopping = true;
            dialog.CloseButtonText = "";
            progress.Text = Tr.T("entry-stopping");
            Kit.Announce(progress, progress.Text);
            if (asked > 0) _ = Ask("cancelCreateMap", new { asked });
        };
        // A reading that failed in a way that may pass can be tried again from here.
        dialog.PrimaryButtonClick += (_, _) => again = true;
        var opened = new TaskCompletionSource();
        dialog.Opened += (_, _) => opened.TrySetResult();
        var shown = ShowDialog(dialog);
        // Another dialog may be open; then this one never appears and nothing is started.
        if (await Task.WhenAny(opened.Task, shown) != opened.Task) { ShowMessage(Tr.T("entry-another-dialog-still-open"), error: true); return; }
        // Notices from the host while the map is made (an import that found nothing) belong in this dialog.
        var notices = new List<string>();
        void Heard(string tone, string text) => notices.Add(text);
        async Task<bool> Step(int i, Func<Task<bool>> work)
        {
            rows[i].Set("doing");
            Kit.Announce(rows[i].Row, Tr.T("entry-text", ("names", names[i])));
            bool ok;
            try { ok = await work(); }
            catch (HostClient.HostError e) { ok = false; result.Text = e.Message; }
            catch (Exception e) { ok = false; result.Text = Tr.T("entry-something-unexpected-happened-didn"); App.Problem(e); }
            rows[i].Set(ok ? "done" : stopped ? "stopped" : "failed");
            return ok;
        }
        var made = false;
        var reopened = false;
        try
        {
            string? map = null;
            CreatingState? state = null;
            var ok = await Step(0, async () =>
            {
                if (!Host.Connected) await Connect();
                if (stopping) { stopped = true; result.Text = Tr.T("entry-stopped-no-map-was"); return false; }
                if (!Host.Connected) { result.Text = Tr.T("entry-background-service-isn-t"); return false; }
                Host.Message += Heard;
                try
                {
                    var reply = redraw ? await Host.CallAsync("draftFromCode", new { }) : await Host.CallAsync("createMap", new { repo });
                    // A folder Coevon already keeps a map for: the host has opened that map.
                    reopened = reply.TryGetProperty("opened", out var o) && o.ValueKind == System.Text.Json.JsonValueKind.True;
                    if (reopened) { dialog.CloseButtonText = ""; return HostOpened(repo, out map, result); }
                    asked = reply.TryGetProperty("asked", out var a) && a.TryGetInt64(out var n) ? n : 0;
                    if (asked <= 0) { result.Text = Tr.T("entry-map-wasn-t-made"); return false; }
                    // Stop may have been clicked while the host was choosing between opening and drafting.
                    if (stopping) await Ask("cancelCreateMap", new { asked });
                    // The host reads in the background and says which part it is at, for as long as it takes: a large
                    // project with its libraries takes minutes. Each part has its own time limit in the host, so a
                    // reading that is stuck ends there; the person can stop it at any time.
                    var watch = System.Diagnostics.Stopwatch.StartNew();
                    string? announced = null;
                    while ((state = Host.Get<CreatingState>("creating")) is not { } c || c.Asked != asked || c.State is "reading" or "stopping")
                    {
                        if (!Host.Connected) { result.Text = Tr.T("entry-background-service-disconnected-map"); return false; }
                        if (!stopping && state is { Stage: { } stage } && state.Asked == asked)
                        {
                            var part = Tr.T("entry-stage-" + stage);
                            progress.Text = Tr.T("entry-stage-now", ("stage", part), ("time", Elapsed(watch.Elapsed)))
                                + (stage == "unreadable" ? "\n" + Tr.T("entry-stage-unreadable-why") : "");
                            if (part != announced) { announced = part; Kit.Announce(progress, part); }
                        }
                        await Task.Delay(250);
                    }
                }
                finally { Host.Message -= Heard; }
                // Reading is over; opening the map takes a moment and is not stopped halfway.
                dialog.CloseButtonText = "";
                progress.Text = "";
                if (state.State == "cancelled") { stopped = true; result.Text = Tr.T("entry-stopped-no-map-was"); return false; }
                if (state.State == "failed")
                {
                    if (state.Opened) { reopened = true; return HostOpened(repo, out map, result); }
                    result.Text = state.Problem ?? Tr.T("entry-map-wasn-t-made");
                    if (state.Retry) { dialog.PrimaryButtonText = Tr.T("entry-read-again"); dialog.IsPrimaryButtonEnabled = true; }
                    return false;
                }
                // The host opens the new map for this repository; anything else means it is not the one just made.
                return HostOpened(repo, out map, result);
            });
            ok = ok && await Step(1, async () =>
            {
                await OpenMap(map!, repo, openedInHost: true);
                if (!Opened(map!)) result.Text = Tr.T("entry-map-was-made-but");
                return Opened(map!);
            });
            var said = new List<string>(notices);
            if (ok && reopened)
            {
                made = true;
                var message = Tr.T("entry-repository-already-has-map");
                ShowMessage(state?.Problem is { Length: > 0 } reason ? message + " " + reason : message);
            }
            else if (ok && state is { State: "done", Summary: { } s })
            {
                made = true;
                var share = s.Files > 0 ? Tr.T("entry-from-map-you-can", ("files", s.Files), ("covered", s.Covered)) : "";
                ShowMessage(Tr.T("entry-draft-made-was-worked", ("stages", s.Stages), ("steps", s.Steps), ("share", share)));
            }
            else if (ok)
            {
                var why = state?.Problem ?? Tr.T("entry-no-function-in-code");
                if (!why.EndsWith('。') && !why.EndsWith('.')) why += Tr.T("group-drawn-end");
                said.Add(Tr.T("entry-map-with-no-steps", ("why", why)));
            }
            else if (result.Text.Length > 0) said.Add(result.Text);
            else said.Add(Tr.T("entry-not-made-reason-in"));
            result.Text = string.Join("\n", said);
            Kit.Announce(result, result.Text);
        }
        finally
        {
            progress.Text = "";
            running = false;
            dialog.CloseButtonText = Tr.T("library-close");
            dialog.DefaultButton = ContentDialogButton.Close;
        }
        // A first map that came out of the code, or the map the folder already had, is the answer itself: the dialog steps
        // aside and the map is in front.
        if (made) dialog.Hide();
        await shown;
        if (again) await CreateMapAsync(repo, redraw);
    }

    /// <summary>The map the host has just opened for this folder, when it is that folder's; otherwise says it wasn't.</summary>
    bool HostOpened(string repo, out string? map, TextBlock result)
    {
        map = null;
        var project = Host.Get<ProjectState>("project");
        if (project?.Map is not { Length: > 0 } path || !SamePath(project.Repo, repo))
        {
            result.Text = Tr.T("entry-map-wasn-t-made-2");
            return false;
        }
        map = Plain(path);
        return true;
    }

    /// <summary>How long something has taken, the way a clock shows it: 0:45, 3:07, 1:02:30.</summary>
    static string Elapsed(TimeSpan t) =>
        t.TotalHours >= 1 ? $"{(int)t.TotalHours}:{t.Minutes:00}:{t.Seconds:00}" : $"{(int)t.TotalMinutes}:{t.Seconds:00}";

    static void AutomationLive(FrameworkElement element) =>
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetLiveSetting(element, Microsoft.UI.Xaml.Automation.Peers.AutomationLiveSetting.Polite);

    /// <summary>One step of building a map: waiting, under way, done or failed, by icon and word as well as colour.</summary>
    sealed class MapStep
    {
        readonly string name;
        readonly ContentControl sign = new() { Width = 16, Height = 16, VerticalAlignment = VerticalAlignment.Center };
        readonly TextBlock text = new() { VerticalAlignment = VerticalAlignment.Center };
        public readonly StackPanel Row;

        public MapStep(string name)
        {
            this.name = name;
            Row = Kit.Row(12, sign, text);
            Set("waiting");
        }

        public void Set(string state)
        {
            sign.Content = state switch
            {
                "doing" when Motion.Enabled => new ProgressRing { IsActive = true, Width = 16, Height = 16 },
                "doing" => Kit.QuietIcon("\uE916"),
                "done" => Kit.Icon("\uE73E"),
                "failed" => Kit.Icon("\uE711"),
                // Stopped by the person: not a failure.
                "stopped" => Kit.QuietIcon("\uE71A"),
                _ => Kit.QuietIcon("\uEA3A"),
            };
            var word = state switch
            {
                "doing" => Tr.T("tasks-in-progress"), "done" => Tr.T("run-done-2"), "failed" => Tr.T("entry-didn-t-succeed"),
                "stopped" => Tr.T("entry-stopped-word"), _ => Tr.T("run-waiting-2"),
            };
            text.Text = Tr.T("entry-text-2", ("name", name), ("word", word));
            text.Style = Res.Style(state == "waiting" ? "HintTextStyle" : "BodyTextBlockStyle");
            Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(Row, text.Text);
        }
    }

    async Task<bool> DraftMapAsync()
    {
        if (!await Ask("draftMap")) return false;
        ShowMessage(Tr.T("entry-draw-architecture-map-was"));
        GoTo("todo");
        return true;
    }

    /// <summary>Where the map work of this kind is now: still on the to-do list, or already a task.</summary>
    void GoToMapWork(string kind) => GoTo(Host.Get<TodoState>("todos")?.Items.Any(i => i.Map?.Kind == kind) == true ? "todo" : "tasks");

    /// <summary>
    /// A map with no steps shows what to do about it over the map pages, on an opaque card so nothing under it can be reached.
    /// The work pages stay usable, since that is where the drawing is reviewed and sent out.
    /// </summary>
    void ShowMapEmpty()
    {
        var d = Data;
        var state = Host.Get<ProjectState>("project")?.MapState;
        var on = d != null && d.Nodes.Count == 0 && OnMap && EmptyHost.Visibility != Visibility.Visible;
        MapEmptyHost.Visibility = on ? Visibility.Visible : Visibility.Collapsed;
        // The map pages under the card are gone, not just hidden, so neither Tab nor a screen reader reaches them.
        if (on) PageHost.Visibility = Visibility.Collapsed;
        else if (EmptyHost.Visibility != Visibility.Visible) PageHost.Visibility = Visibility.Visible;
        if (!on) { MapEmptyHost.Child = null; mapEmptyKey = null; return; }
        var drawing = state?.Pending == "draft";
        var queued = drawing && Host.Get<TodoState>("todos")?.Items.Any(i => i.Map?.Kind == "draft") == true;
        // Whether the host is connected only matters while the card offers to start drawing or to dispatch it.
        var asksHost = !drawing || queued;
        // A map that can come from its code offers that first, while no agent is already drawing it.
        var fromCode = state?.FromCode == true && (!drawing || queued);
        var key = KeyedStack.Version(drawing, queued, fromCode, d!.MapPath, asksHost && Host.Connected);
        if (key == mapEmptyKey && MapEmptyHost.Child != null) return;
        var first = MapEmptyHost.Child == null;
        mapEmptyKey = key;
        StackPanel panel;
        Button? needsHost = null;
        if (fromCode)
        {
            needsHost = Kit.Primary("\uE8A5", Tr.T("entry-draft-from-code"), DraftFromCode);
            panel = Kit.Empty("\uE707", Tr.T("entry-map-has-no-steps"), Tr.T("entry-draft-from-code-or-agent"), needsHost);
            // The agent's way stays, quieter, under the one thing to do.
            var agent = queued
                ? Kit.Ghost("\uE9D5", Tr.T("todo-review"), ReviewMapWork)
                : Kit.Ghost("\uE716", Tr.T("entry-have-agent-draw-map"), DraftMapAsync);
            agent.HorizontalAlignment = HorizontalAlignment.Center;
            panel.Children.Add(agent);
        }
        else if (!drawing)
        {
            needsHost = Kit.Primary("\uE8A5", Tr.T("entry-have-agent-draw-map"), DraftMapAsync);
            panel = Kit.Empty("\uE707", Tr.T("entry-map-has-no-steps"),
                Tr.T("entry-agent-reads-code-architecture"), needsHost);
        }
        else if (queued)
        {
            needsHost = Kit.Primary("\uE9D5", Tr.T("todo-review"), ReviewMapWork);
            panel = Kit.Empty("\uE707", Tr.T("entry-map-drawing-work-in"), Tr.T("entry-once-you-review-dispatch"),
                needsHost);
        }
        else panel = Kit.Empty("\uE707", Tr.T("entry-map-being-drawn"), Tr.T("entry-once-agent-finishes-you"),
            Kit.Primary("\uE8A5", Tr.T("entry-see-progress"), () => GoToMapWork("draft")));
        // A disabled button shows no tooltip and takes no focus, so the reason is written under it.
        if (needsHost != null && !Host.Connected)
        {
            needsHost.IsEnabled = false;
            var why = Kit.Hint(HostAway);
            why.TextAlignment = TextAlignment.Center;
            panel.Children.Add(why);
        }
        MapEmptyHost.Child = panel;
        if (!first) Moves.Changed(panel);
    }

    static string HostAway => Tr.T("entry-background-service-isn-t-2");

    /// <summary>Opens the dispatch review of the to-do list, where the map work waits; the person still confirms it there.</summary>
    void ReviewMapWork()
    {
        GoTo("todo");
        _ = Ask("prepareReview", new { proposal = (int?)null });
    }

    /// <summary>A button that needs the host says so when the host is not connected.</summary>
    FrameworkElement Connected(Button button) => Kit.Blocked(button, Host.Connected ? null : HostAway);

    /// <summary>Which places no longer match the code, and one action: let an Agent fix just those steps.</summary>
    void ShowProblems()
    {
        if (Data is not { } d || d.Problems.Count == 0) return;
        var flyout = new Flyout { Placement = Microsoft.UI.Xaml.Controls.Primitives.FlyoutPlacementMode.TopEdgeAlignedLeft };
        // An empty map has nothing to fix; what it needs is drawing.
        if (d.Nodes.Count == 0)
        {
            flyout.Content = new Border
            {
                Width = 380,
                Child = Kit.Column(12, Kit.Strong(Tr.T("entry-map-has-no-steps")), Kit.Hint(Tr.T("entry-nothing-fix-yet-have")),
                    Host.Get<ProjectState>("project")?.MapState?.Pending == "draft"
                        ? Kit.Secondary("\uE8A5", Tr.T("entry-map-drawing-work-already"), () => { flyout.Hide(); GoToMapWork("draft"); })
                        : Connected(Kit.Primary("\uE8A5", Tr.T("entry-have-agent-draw-map"), async () =>
                        {
                            if (!await DraftMapAsync()) return false;
                            flyout.Hide();
                            return true;
                        }))),
            };
            flyout.ShowAt(StProblems);
            return;
        }
        var pending = Host.Get<ProjectState>("project")?.MapState?.Pending == "fix";
        Button act = pending
            ? Kit.Secondary("\uE8A5", Tr.T("entry-map-fixing-work-already"), () => { flyout.Hide(); GoToMapWork("fix"); })
            : Kit.Primary("\uE90F", Tr.T("entry-have-agent-fix-map"), async () =>
            {
                if (!await Ask("fixMap")) return false;
                flyout.Hide();
                ShowMessage(Tr.T("entry-update-map-was-added"));
                GoTo("todo");
                return true;
            });
        var why = Host.Connected ? null : Kit.Hint(HostAway);
        act.IsEnabled = Host.Connected;
        const int shown = 40;
        var text = string.Join("\n", d.Problems.Take(shown)) + (d.Problems.Count > shown ? Tr.T("entry-more", ("shown", d.Problems.Count - shown)) : "");
        var details = Kit.Disclosure(Tr.T("entry-see-which-ones"), () => new ScrollViewer { MaxHeight = 240, Content = Kit.Mono(text) });
        flyout.Content = new Border
        {
            Width = 380,
            Child = Kit.Column(12, Kit.Strong(Tr.T("entry-match-code", ("count", d.Problems.Count))),
                Kit.Hint(Tr.T("entry-usually-function-was-renamed")), details, act, why),
        };
        flyout.ShowAt(StProblems);
    }
}
