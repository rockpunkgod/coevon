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

    /// <summary>
    /// Picks a code folder and gives it a first map from its code, with no model: the host reads the code and composes the
    /// map in the background (seconds), then the map opens with a note that nobody has looked at it yet. The dialog shows
    /// the two steps as they happen and says them to a screen reader too; it cannot be closed while a step runs. When the
    /// code gives nothing to draw, the map has no steps yet and says why, and an agent can still draw it. A project that
    /// was open stays open when the first step fails.
    /// </summary>
    async Task CreateMapAsync(string? chosen = null)
    {
        if ((chosen ?? await PickRepoAsync()) is not { Length: > 0 } repo) return;
        var inside = Path.Combine(repo, "docs", "arch-map.json");
        if (File.Exists(inside))
        {
            await OpenMap(repo);
            // A map that did not load says why on the page itself; that reason is not covered with a vaguer one.
            if (Opened(inside)) ShowMessage("这个仓库已经有地图，已经打开。");
            return;
        }
        string[] names = ["读代码，起草地图", "打开地图"];
        var rows = names.Select(n => new MapStep(n)).ToArray();
        var result = Kit.Hint("");
        AutomationLive(result);
        var folder = Path.GetFileName(repo.TrimEnd('\\', '/'));
        var running = true;
        var stopping = false;
        var dialog = new ContentDialog
        {
            Title = "给仓库建地图", CloseButtonText = "停止", DefaultButton = ContentDialogButton.None, IsPrimaryButtonEnabled = false,
            Content = Kit.Column(12,
                Kit.Hint($"仓库：{(folder.Length > 0 ? folder : repo)}。只读代码，不调用模型；地图放在程序自己的数据目录里，不往仓库里写文件。"),
                Kit.Column(8, rows.Select(r => (UIElement)r.Row).ToArray()), result),
        };
        dialog.Closing += (_, args) => { if (running) args.Cancel = true; };
        // While the code is read the person can stop it: nothing is saved or opened, and the dialog says so.
        dialog.CloseButtonClick += (sender, args) =>
        {
            if (!running) return;
            args.Cancel = true;
            if (stopping) return;
            stopping = true;
            dialog.CloseButtonText = "";
            _ = Ask("cancelCreateMap");
        };
        var opened = new TaskCompletionSource();
        dialog.Opened += (_, _) => opened.TrySetResult();
        var shown = ShowDialog(dialog);
        // Another dialog may be open; then this one never appears and nothing is started.
        if (await Task.WhenAny(opened.Task, shown) != opened.Task) { ShowMessage("另一个对话框还开着，关掉它再建地图。", error: true); return; }
        // Notices from the host while the map is made (an import that found nothing) belong in this dialog.
        var notices = new List<string>();
        void Heard(string tone, string text) => notices.Add(text);
        async Task<bool> Step(int i, Func<Task<bool>> work)
        {
            rows[i].Set("doing");
            Kit.Announce(rows[i].Row, $"正在{names[i]}");
            bool ok;
            try { ok = await work(); }
            catch (HostClient.HostError e) { ok = false; result.Text = e.Message; }
            catch (Exception e) { ok = false; result.Text = "出了意外，没有完成。原因已经记录在日志里。"; App.Problem(e); }
            rows[i].Set(ok ? "done" : "failed");
            return ok;
        }
        var made = false;
        try
        {
            string? map = null;
            CreatingState? state = null;
            var ok = await Step(0, async () =>
            {
                if (!Host.Connected) await Connect();
                if (!Host.Connected) { result.Text = "后台服务没有连上，暂时建不了地图。重新连接后再试。"; return false; }
                Host.Message += Heard;
                try
                {
                    var reply = await Host.CallAsync("createMap", new { repo });
                    var asked = reply.TryGetProperty("asked", out var a) && a.TryGetInt64(out var n) ? n : 0;
                    // The host reads in the background and says when it is done; a large repository takes seconds.
                    var deadline = DateTime.UtcNow.AddMinutes(10);
                    while ((state = Host.Get<CreatingState>("creating")) is not { } c || c.Asked != asked || c.State == "reading")
                    {
                        if (stopping) { result.Text = "已经停下，没有建地图。"; return false; }
                        if (DateTime.UtcNow > deadline)
                        {
                            _ = Ask("cancelCreateMap");
                            result.Text = "读代码太久了，已经停下。可以稍后再试。";
                            return false;
                        }
                        if (!Host.Connected) { result.Text = "后台服务断开了，地图没有建成。重新连接后再试。"; return false; }
                        await Task.Delay(150);
                    }
                }
                finally { Host.Message -= Heard; }
                // Reading is over; opening the map takes a moment and is not stopped halfway.
                dialog.CloseButtonText = "";
                if (state.State == "cancelled") { result.Text = "已经停下，没有建地图。"; return false; }
                if (state.State == "failed") { result.Text = state.Problem ?? "地图没有建成。"; return false; }
                // The host opens the new map for this repository; anything else means it is not the one just made.
                var project = Host.Get<ProjectState>("project");
                if (project?.Map is not { Length: > 0 } path || !SamePath(project.Repo, repo))
                {
                    result.Text = "地图没有建出来，原因已记在消息里。";
                    return false;
                }
                map = Plain(path);
                return true;
            });
            ok = ok && await Step(1, async () =>
            {
                await OpenMap(map!, repo);
                if (!Opened(map!)) result.Text = "地图建好了，但没能打开。可以从“打开地图”里打开它。";
                return Opened(map!);
            });
            var said = new List<string>(notices);
            if (ok && state is { State: "done", Summary: { } s })
            {
                made = true;
                var share = s.Files > 0 ? $"，从地图能走到 {s.Files} 个源文件中的 {s.Covered} 个" : "";
                ShowMessage($"草图建好了：{s.Stages} 段、{s.Steps} 步{share}。它是由代码推出来的，还没有人审过。");
            }
            else if (ok)
            {
                var why = state?.Problem ?? "代码里没有找到能画进地图的函数。";
                if (!why.EndsWith('。')) why += "。";
                said.Add($"{why}已经建了一张还没有步骤的地图，可以让 Agent 来画。");
            }
            else if (result.Text.Length > 0) said.Add(result.Text);
            else said.Add("没有建成。原因在窗口下方的消息里。");
            result.Text = string.Join("\n", said);
            Kit.Announce(result, result.Text);
        }
        finally
        {
            running = false;
            dialog.CloseButtonText = "关闭";
            dialog.DefaultButton = ContentDialogButton.Close;
        }
        // A first map that came out of the code is the answer itself: the dialog steps aside and the map is in front.
        if (made) dialog.Hide();
        await shown;
    }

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
                _ => Kit.QuietIcon("\uEA3A"),
            };
            var word = state switch { "doing" => "进行中", "done" => "完成", "failed" => "没有成功", _ => "等待" };
            text.Text = $"{name}　{word}";
            text.Style = Res.Style(state == "waiting" ? "HintTextStyle" : "BodyTextBlockStyle");
            Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(Row, text.Text);
        }
    }

    async Task<bool> DraftMapAsync()
    {
        if (!await Ask("draftMap")) return false;
        ShowMessage("“画架构地图”已加入待办清单。");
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
        var key = KeyedStack.Version(drawing, queued, d!.MapPath, asksHost && Host.Connected);
        if (key == mapEmptyKey && MapEmptyHost.Child != null) return;
        var first = MapEmptyHost.Child == null;
        mapEmptyKey = key;
        StackPanel panel;
        Button? needsHost = null;
        if (!drawing)
        {
            needsHost = Kit.Primary("\uE8A5", "让 Agent 画地图", DraftMapAsync);
            panel = Kit.Empty("\uE707", "这张地图还没有步骤",
                "让 Agent 按架构地图的方法读代码，画出各段、步骤和接口。画好以后作为一份地图更新给你审，审过才生效。", needsHost);
        }
        else if (queued)
        {
            needsHost = Kit.Primary("\uE9D5", "审阅并派工", ReviewMapWork);
            panel = Kit.Empty("\uE707", "画地图的工作在待办清单里", "审阅并派工以后，Agent 开始画。画好以后作为一份地图更新给你审，各段和步骤就会出现在这里。",
                needsHost);
        }
        else panel = Kit.Empty("\uE707", "地图正在画", "Agent 画完、你审过之后，各段和步骤就会出现在这里。",
            Kit.Primary("\uE8A5", "去看进度", () => GoToMapWork("draft")));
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

    const string HostAway = "后台服务没有连上，暂时派不了。重新连接后再试。";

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
                Child = Kit.Column(12, Kit.Strong("这张地图还没有步骤"), Kit.Hint("没有可以补的地方。让 Agent 先把地图画出来。"),
                    Host.Get<ProjectState>("project")?.MapState?.Pending == "draft"
                        ? Kit.Secondary("\uE8A5", "画地图的工作已经在做，去看进度", () => { flyout.Hide(); GoToMapWork("draft"); })
                        : Connected(Kit.Primary("\uE8A5", "让 Agent 画地图", async () =>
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
            ? Kit.Secondary("\uE8A5", "补地图的工作已经在做，去看进度", () => { flyout.Hide(); GoToMapWork("fix"); })
            : Kit.Primary("\uE90F", "让 Agent 补地图", async () =>
            {
                if (!await Ask("fixMap")) return false;
                flyout.Hide();
                ShowMessage("“更新地图”已加入待办清单，只改和代码对不上的这些步骤。");
                GoTo("todo");
                return true;
            });
        var why = Host.Connected ? null : Kit.Hint(HostAway);
        act.IsEnabled = Host.Connected;
        const int shown = 40;
        var text = string.Join("\n", d.Problems.Take(shown)) + (d.Problems.Count > shown ? $"\n……还有 {d.Problems.Count - shown} 处" : "");
        var details = Kit.Disclosure("看是哪几处", () => new ScrollViewer { MaxHeight = 240, Content = Kit.Mono(text) });
        flyout.Content = new Border
        {
            Width = 380,
            Child = Kit.Column(12, Kit.Strong($"{d.Problems.Count} 处地图和代码对不上"),
                Kit.Hint("通常是函数改了名、挪了文件或被删掉。让 Agent 只改这些步骤，改完作为地图更新给你审。"), details, act, why),
        };
        flyout.ShowAt(StProblems);
    }
}
