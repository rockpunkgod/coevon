using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Input;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;
using Windows.System;

namespace ArchMap.Views;

/// <summary>
/// Questions, technical plans and business proposals. Every reply is read-only, and a proposal only becomes work through the
/// to-do list or the dispatch review. What is typed stays the user's: nothing clears it except sending it.
/// </summary>
public sealed partial class ChatPane : UserControl
{
    static readonly string[] Modes = ["Ask", "Plan", "Business"];
    static readonly string[] Providers = ["codex", "claude", "gemini"];

    readonly IShell shell;
    readonly SelectorBar modeBar = new();
    readonly ToggleButton historyButton;
    readonly KeyedStack turns = new(16, animate: false);
    readonly ScrollViewer scroll;
    readonly Border empty = new() { IsHitTestVisible = false }, pager = new(), context = new(), feedback = new();
    readonly TextBox input;
    readonly Button modelButton, sendButton, stopButton;
    readonly TextBlock modelText = new() { TextTrimming = TextTrimming.CharacterEllipsis, FontSize = 12 };
    readonly DispatcherTimer tick = new() { Interval = TimeSpan.FromSeconds(1) };
    readonly DispatcherQueueTimerWrapper draftTimer;
    readonly Dictionary<int, TagStrip> strips = [];
    readonly Flyout scopeFlyout = new() { Placement = FlyoutPlacementMode.Top };
    Button? scopeButton;
    string? scopeKey;
    TextBlock? liveText, liveNow, liveClock;
    Action? refreshModel;
    ChatState? state;
    string contextKey = "", saved = "";
    string? project;
    long startedAt;
    bool syncing, follow = true, jump, sending;
    string shownTurns = "";

    public ChatPane(IShell shell)
    {
        this.shell = shell;
        IsTabStop = true;
        UseSystemFocusVisuals = false;
        foreach (var name in new[] { "问答", "技术计划", "业务需求" }) modeBar.Items.Add(new SelectorBarItem { Text = name });
        modeBar.SelectionChanged += (_, _) =>
        {
            var index = modeBar.SelectedItem == null ? -1 : modeBar.Items.IndexOf(modeBar.SelectedItem);
            if (!syncing && index >= 0 && state?.Mode != Modes[index]) _ = shell.Ask("setChat", new { mode = Modes[index] });
        };
        historyButton = new ToggleButton { Content = Kit.Icon("\uE81C"), Padding = new Thickness(8), BorderThickness = new Thickness(0), VerticalAlignment = VerticalAlignment.Center };
        AutomationProperties.SetName(historyButton, "显示这个项目的全部对话");
        ToolTipService.SetToolTip(historyButton, "显示这个项目的全部对话");
        historyButton.Click += (_, _) => _ = shell.Ask("setChat", new { history = historyButton.IsChecked == true });
        var fresh = Kit.IconButton("\uE70F", "新对话", () => _ = NewAsync());
        fresh.VerticalAlignment = VerticalAlignment.Center;
        var head = Kit.Split(modeBar, Kit.Row(0, historyButton, fresh), 4);
        head.Padding = new Thickness(4, 0, 4, 0);

        scroll = Kit.Scroll(turns, new Thickness(12, 8, 16, 12));
        // A new message moves to the end. A reply being written is followed only while the user is already there, and
        // opening a tag never moves what they are reading.
        scroll.ViewChanged += (_, _) => follow = scroll.ScrollableHeight - scroll.VerticalOffset < 24;
        turns.SizeChanged += (_, _) =>
        {
            if (!jump && !(follow && state?.Live != null)) return;
            jump = false;
            scroll.ChangeView(null, double.MaxValue, null, disableAnimation: true);
        };

        input = new TextBox
        {
            AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 40, MaxHeight = 160, BorderThickness = new Thickness(0),
            Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent),
        };
        // The card around the box shows focus, so the box itself stays quiet.
        foreach (var key in new[] { "TextControlBackgroundFocused", "TextControlBackgroundPointerOver", "TextControlBorderBrushFocused" })
            input.Resources[key] = new SolidColorBrush(Microsoft.UI.Colors.Transparent);
        input.Resources["TextControlBorderThemeThicknessFocused"] = new Thickness(0);
        AutomationProperties.SetName(input, "对话草稿");
        ScrollViewer.SetVerticalScrollBarVisibility(input, ScrollBarVisibility.Auto);
        draftTimer = new(DispatcherQueue, TimeSpan.FromMilliseconds(500), SaveDraft);
        input.TextChanged += (_, _) => { if (!syncing) draftTimer.Restart(); ShowSend(); };
        input.LostFocus += (_, _) => SaveDraft();
        input.PreviewKeyDown += OnInputKey;

        var file = Kit.IconButton("\uE723", "添加项目文件，也可以直接输入 @路径", () => { });
        file.Click += (_, _) => ShowFiles(file);
        var commands = Kit.IconButton("\uE756", "打开命令，也可以在空白草稿里输入 /", () => { });
        commands.Click += (_, _) => ShowCommands(commands);
        modelButton = new Button { Content = modelText, Style = Res.Style("GhostButtonStyle"), MinHeight = 28, Padding = new Thickness(8, 4, 8, 4), HorizontalAlignment = HorizontalAlignment.Left };
        modelButton.Click += (_, _) => ShowModel();
        var scope = Kit.IconButton("\uE946", "查看会发送哪些内容", () => { });
        // What goes to the Agent is listed before sending, item by item with its size, and says whether the Agent can read more.
        // Opened in code, not through Button.Flyout, so a screen reader's or a keyboard's press opens it too. A second press closes it.
        scope.Click += (_, _) =>
        {
            if (scopeFlyout.IsOpen) scopeFlyout.Hide();
            else scopeFlyout.ShowAt(scope);
        };
        scopeButton = scope;
        AutomationProperties.SetName(scope, "这次提供给 Agent 的内容");
        ToolTipService.SetToolTip(scope, "这次提供给 Agent 的内容");
        sendButton = Kit.Secondary("\uE724", "发送", () => _ = SendAsync(), "只读发送（Ctrl+Enter）");
        stopButton = Kit.Secondary("\uE71A", "停止", () => shell.Ask("stopChat"));
        var tools = new Grid { ColumnSpacing = 4 };
        for (var i = 0; i < 3; i++)
            tools.ColumnDefinitions.Add(new ColumnDefinition { Width = i == 1 ? new GridLength(1, GridUnitType.Star) : GridLength.Auto });
        var right = Kit.Row(4, scope, stopButton, sendButton);
        Grid.SetColumn(modelButton, 1);
        Grid.SetColumn(right, 2);
        Kit.Fill(tools, Kit.Row(0, file, commands), modelButton, right);
        var composer = new Border { Style = Res.Style("ComposerStyle"), Child = Kit.Column(8, feedback, context, input, tools) };
        input.GotFocus += (_, _) => composer.Style = Res.Style("ComposerFocusedStyle");
        input.LostFocus += (_, _) => composer.Style = Res.Style("ComposerStyle");

        var grid = new Grid();
        for (var i = 0; i < 4; i++)
            grid.RowDefinitions.Add(new RowDefinition { Height = i == 1 ? new GridLength(1, GridUnitType.Star) : GridLength.Auto });
        foreach (var (element, row) in new (FrameworkElement, int)[] { (head, 0), (empty, 1), (scroll, 1), (pager, 2), (composer, 3) })
        {
            Grid.SetRow(element, row);
            grid.Children.Add(element);
        }
        AutomationProperties.SetName(scroll, "对话内容");
        Content = grid;
        tick.Tick += (_, _) => { if (liveClock != null) liveClock.Text = Kit.Since(startedAt); };
        ShowSend();
    }

    public void FocusInput() => DispatcherQueue.TryEnqueue(() => App.Guard(() => input.Focus(FocusState.Programmatic)));
    public bool OwnsFocus(object? focused) => ReferenceEquals(focused, input);

    // ------------------------------------------------------------------ state

    public void Refresh()
    {
        state = shell.Host.Get<ChatState>("chat");
        var connected = shell.Host.Connected;
        input.IsEnabled = connected && state != null;
        modeBar.IsEnabled = historyButton.IsEnabled = modelButton.IsEnabled = connected && state != null;
        if (state is not { } c) { turns.Clear(); strips.Clear(); tick.Stop(); ShowSend(); return; }
        // Business requirements lead to dispatch: they belong to the strict workflow, an extension.
        modeBar.Items[2].Visibility = shell.Strict ? Visibility.Visible : Visibility.Collapsed;
        syncing = true;
        try
        {
            modeBar.SelectedItem = modeBar.Items[Math.Max(0, Array.IndexOf(Modes, c.Mode))];
            historyButton.IsChecked = c.History;
            var opened = shell.Host.Get<ProjectState>("project")?.Map;
            var otherProject = opened != project;
            project = opened;
            // The host's draft replaces the box only when the box holds nothing newer than what was saved.
            if (otherProject || (c.Draft != saved && Lines(input.Text) == saved)) input.Text = c.Draft;
            if (otherProject || Lines(input.Text) == c.Draft) saved = c.Draft;
            input.PlaceholderText = c.FeedbackTo != null ? "写清方案要怎么改" : c.Mode switch
            {
                "Ask" => "问这个项目的问题，回答只读，不会改动文件",
                "Plan" => "说明想怎么改，会生成一份技术计划",
                _ => "用自己的话写：谁要完成什么事",
            };
        }
        finally { syncing = false; }
        // Short enough to fit beside the other controls; the full setting stays in the accessible name.
        var full = $"{c.ProviderName} · {(c.Model.Length > 0 ? c.Model : "选择模型")} · {(c.Effort.Length > 0 ? "推理强度" + Kit.EffortName(c.Effort) : "默认推理强度")}";
        // A model whose name already says whose it is (claude-…, gemini-…) does not repeat the provider in front of it.
        var named = c.Model.Length > 0 && c.Model.StartsWith(c.ProviderName + "-", StringComparison.OrdinalIgnoreCase);
        modelText.Text = c.Model.Length == 0 ? $"{c.ProviderName} 选择模型 · {Kit.EffortName(c.Effort)}"
            : named ? $"{c.Model} · {Kit.EffortName(c.Effort)}" : $"{c.ProviderName} {c.Model} · {Kit.EffortName(c.Effort)}";
        AutomationProperties.SetName(modelButton, $"模型设置：{full}");
        ToolTipService.SetToolTip(modelButton, "选择只读 Agent、模型和推理强度");
        refreshModel?.Invoke();
        ShowScope(c);
        ShowContext(c);
        ShowTurns(c);
        ShowSend();
    }

    static string Lines(string text) => text.Replace("\r\n", "\n").Replace('\r', '\n');

    static string Size(int bytes) => bytes < 1024 ? $"{bytes} B" : $"{bytes / 1024.0:0.#} KB";

    static string KindLabel(string kind) => kind switch
    {
        "step" => "步骤",
        "neighbor" => "上下游",
        "criteria" => "验收标准",
        "decision" => "历史决策",
        "file" => "文件",
        _ => "其他",
    };

    /// <summary>
    /// The list behind the send button: what the host will hand the Agent and how big it is, and whether the Agent can also read
    /// the repository itself. Codex works read-only inside the repository; Claude and Gemini see only this material.
    /// </summary>
    void ShowScope(ChatState c)
    {
        var preview = c.Context;
        var provider = c.Provider is { Length: > 0 } p ? p : "codex";
        var access = preview?.Access ?? (provider == "codex" ? "repo" : "material");
        if (scopeButton != null)
        {
            var summary = preview == null ? "这次提供给 Agent 的内容" : $"这次提供给 Agent 的内容：{preview.Items.Count} 项，{Size(preview.Total)}";
            AutomationProperties.SetName(scopeButton, summary);
            ToolTipService.SetToolTip(scopeButton, summary);
        }
        // Rebuilt only when what it says changes, so someone reading it with the keyboard or a screen reader keeps their place.
        var key = KeyedStack.Version(provider, access, preview);
        if (key == scopeKey) return;
        scopeKey = key;
        var who = Kit.Provider(provider);
        var lines = Kit.Column(8, Kit.Strong("这次提供给 Agent 的内容"), Kit.Tone(access == "repo" ? "warn" : "neutral", access == "repo"
            ? $"{who} 会收到下面列出的内容和这次对话。它还能读这个仓库里的文件，但改不了。"
            : $"{who} 只收到下面列出的内容和这次对话，读不了文件，也不能运行命令。"));
        if (preview == null) lines.Children.Add(Kit.Hint("选好步骤或文件后，这里会列出每一项和它的大小。"));
        else
        {
            foreach (var item in preview.Items)
            {
                var name = Kit.Wrap(item.Secret ? Kit.Pill("danger", "疑似密钥") : null, Kit.Hint(KindLabel(item.Kind), wrap: false), Res.Text(item.Label));
                lines.Children.Add(Kit.Split(name, Kit.Hint(Size(item.Bytes), wrap: false)));
            }
            if (preview.Items.Count == 0) lines.Children.Add(Kit.Hint("没有选中的步骤或文件。"));
            lines.Children.Add(Kit.Hint($"合计 {Size(preview.Total)}，上限 {Size(preview.Limit)}。超过上限不会截断，而是不发送。"));
            if (preview.Problem is { Length: > 0 } problem) lines.Children.Add(Kit.Selectable(Kit.Tone("danger", problem)));
        }
        lines.Children.Add(Kit.Hint("对话的正文是：草稿和同一对话最近四轮的问答；修改方案时附上一版；业务需求还附可用角色和地图的编号、名称。"));
        scopeFlyout.Content = new Border { MaxWidth = 380, MaxHeight = 480, Child = Kit.Scroll(lines, new Thickness(0, 0, 12, 0)) };
    }

    public void SaveDraft()
    {
        draftTimer.Stop();
        var text = Lines(input.Text);
        if (state == null || text == saved || !shell.Host.Connected || sending) return;
        saved = text;
        _ = shell.Ask("chatDraft", new { text });
    }

    void ShowSend()
    {
        var live = state?.Live;
        var ready = live == null && !sending && input.Text.Trim().Length > 0 && shell.Host.Connected && state?.Context?.Problem is null or "";
        sendButton.Visibility = live == null ? Visibility.Visible : Visibility.Collapsed;
        sendButton.IsEnabled = ready;
        // It is the main action only when there is something to send.
        sendButton.Style = Res.Style(ready ? "AccentButtonStyle" : "DefaultButtonStyle");
        stopButton.Visibility = live != null ? Visibility.Visible : Visibility.Collapsed;
        stopButton.IsEnabled = live?.Stopping != true;
        stopButton.Content = Kit.Label("\uE71A", live?.Stopping == true ? "正在停止…" : "停止");
    }

    async Task SendAsync()
    {
        if (state == null || state.Live != null || sending) return;
        var text = Lines(input.Text);
        if (text.Trim().Length == 0) return;
        var mode = state.Mode;
        sending = true;
        follow = true;
        draftTimer.Stop();
        ShowSend();
        try
        {
            // The list of what goes out follows the saved draft, so a file just written as @path is in it before anything is checked.
            if (text != saved)
            {
                if (!await shell.Ask("chatDraft", new { text })) return;
                saved = text;
            }
            var context = shell.Host.Get<ChatState>("chat")?.Context;
            if (context?.Problem is { Length: > 0 }) return;
            // Something that looks like a key or password goes out only after the person says so. Nothing is rewritten silently.
            var secrets = context?.Items.Where(i => i.Secret).Select(i => i.Label).Distinct().ToList() ?? [];
            if (secrets.Count > 0 && !await shell.Confirm("附件里有疑似密钥",
                    $"{string.Join("、", secrets)} 里有看起来像密钥或密码的内容。发给 Agent 以后收不回来。确定要发送吗？", "仍要发送"))
                return;
            var request = secrets.Count > 0 ? (object)new { mode, text, allowSecrets = true } : new { mode, text };
            if (await shell.Ask("sendChat", request) && Lines(input.Text) == text)
            {
                saved = "";
                input.Text = "";
            }
        }
        finally
        {
            sending = false;
            ShowSend();
        }
    }

    async Task NewAsync()
    {
        if (state?.Live != null && !await shell.Confirm("开始新对话？", "正在生成的回复会停止。旧对话和没有发送的草稿都会保留。", "停止并开始")) return;
        await shell.Ask("newChat");
        FocusInput();
    }

    void OnInputKey(object sender, KeyRoutedEventArgs e)
    {
        var ctrl = InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Control).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down);
        if (ctrl && e.Key == VirtualKey.Enter)
        {
            _ = SendAsync();
            e.Handled = true;
        }
        else if (!ctrl && input.Text.Length == 0 && e.Key == VirtualKey.Divide || (int)e.Key == 191 && !ctrl && input.Text.Length == 0 &&
                 !InputKeyboardSource.GetKeyStateForCurrentThread(VirtualKey.Shift).HasFlag(Windows.UI.Core.CoreVirtualKeyStates.Down))
        {
            ShowCommands(input);
            e.Handled = true;
        }
    }

    // ------------------------------------------------------------------ composer

    void ShowContext(ChatState c)
    {
        var selected = shell.Sel.Where(id => !c.Steps.Contains(id)).ToList();
        var key = KeyedStack.Version(c.Steps, c.Files, selected, c.FeedbackTo, c.Context?.Problem);
        if (key == contextKey) return;
        contextKey = key;
        var chips = new WrapPanel();
        Button Chip(string glyph, string text, string name, Action act)
        {
            var b = Kit.Ghost(glyph, text, act, name);
            b.MinHeight = 24;
            b.Padding = new Thickness(8, 2, 8, 2);
            b.FontSize = 12;
            b.MaxWidth = 260;
            AutomationProperties.SetName(b, name);
            return b;
        }
        foreach (var step in c.Steps) chips.Children.Add(Chip("\uE711", step, $"从上下文中移除 {step}", () => _ = shell.Ask("chatContext", new { removeStep = step })));
        foreach (var file in c.Files) chips.Children.Add(Chip("\uE711", file, $"移除文件 {file}", () => _ = shell.Ask("chatContext", new { removeFile = file })));
        if (selected.Count > 0)
            chips.Children.Add(Chip("\uE710", shell.Data?.Label(selected) ?? "", "把当前选中的步骤加入上下文", async () =>
            {
                foreach (var id in selected) if (!await shell.Ask("chatContext", new { addStep = id })) return;
            }));
        // A problem with what would be sent (too large, a file that cannot be read) is said where the person types.
        var problem = c.Context?.Problem is { Length: > 0 } p ? Kit.Selectable(Kit.Tone("danger", p)) : null;
        context.Child = chips.Children.Count > 0 || problem != null ? Kit.Column(4, chips.Children.Count > 0 ? chips : null, problem) : null;
        feedback.Child = c.FeedbackTo == null ? null : Kit.Split(Kit.Tone("accent", "正在修改当前方案，请填写反馈。"),
            Kit.Ghost(null, "取消反馈", () => shell.Ask("chatFeedback", new { index = (int?)null })));
    }

    /// <summary>The map selection changed, so the "add selected" chip may too.</summary>
    public void SelectionChanged() { if (state is { } c) ShowContext(c); }

    void ShowFiles(FrameworkElement at)
    {
        var known = shell.Data is { } d
            ? d.Nodes.Select(n => n.Id).Concat(d.Modules.Select(m => m.Id)).SelectMany(d.CodeOf).Select(a => MapData.SplitAnchor(a).File).Distinct().Order().ToList()
            : [];
        var box = new AutoSuggestBox { PlaceholderText = "项目相对路径", Width = 300, QueryIcon = new SymbolIcon(Symbol.Add), ItemsSource = known.Take(12).ToList() };
        AutomationProperties.SetName(box, "项目文件");
        var flyout = new Flyout { Content = Kit.Column(8, Kit.Hint("选择地图登记过的文件，或者输入项目里的其他路径。"), box), Placement = FlyoutPlacementMode.Top };
        box.TextChanged += (_, e) =>
        {
            if (e.Reason == AutoSuggestionBoxTextChangeReason.UserInput)
                box.ItemsSource = known.Where(f => f.Contains(box.Text.Trim(), StringComparison.OrdinalIgnoreCase)).Take(12).ToList();
        };
        box.QuerySubmitted += async (_, e) =>
        {
            var file = e.ChosenSuggestion as string ?? e.QueryText.Trim();
            if (file.Length == 0 || !await shell.Ask("chatContext", new { addFile = file })) return;
            flyout.Hide();
            FocusInput();
        };
        flyout.Opened += (_, _) => box.Focus(FocusState.Programmatic);
        flyout.ShowAt(at);
    }

    void ShowCommands(FrameworkElement at)
    {
        var menu = new MenuFlyout { Placement = FlyoutPlacementMode.Top };
        void Add(string glyph, string text, Action act)
        {
            var item = new MenuFlyoutItem { Text = text, Icon = Kit.Icon(glyph) };
            item.Click += (_, _) => act();
            menu.Items.Add(item);
        }
        Add("\uE8BD", "问答", () => _ = shell.Ask("setChat", new { mode = "Ask" }));
        Add("\uE9D5", "技术计划", () => _ = shell.Ask("setChat", new { mode = "Plan" }));
        // Business requirements lead to dispatch: they belong to the strict workflow, an extension.
        if (shell.Strict) Add("\uE82D", "业务需求", () => _ = shell.Ask("setChat", new { mode = "Business" }));
        menu.Items.Add(new MenuFlyoutSeparator());
        Add("\uE70F", "新对话", () => _ = NewAsync());
        Add("\uE716", "角色与模型", () => _ = RolesDialog.ShowAsync(shell));
        menu.Closed += (_, _) => FocusInput();
        menu.ShowAt(at);
    }

    void ShowModel()
    {
        var busy = false;
        var provider = new ComboBox { Header = "只读 Agent", ItemsSource = Providers.Select(Kit.Provider).ToList(), HorizontalAlignment = HorizontalAlignment.Stretch };
        var model = new ComboBox { Header = "模型", IsEditable = true, HorizontalAlignment = HorizontalAlignment.Stretch };
        var effort = new ComboBox { Header = "推理强度", HorizontalAlignment = HorizontalAlignment.Stretch };
        var catalog = Kit.Hint("");
        var reload = Kit.Ghost("\uE72C", "刷新模型", () => shell.Ask("refreshModels"));
        var panel = Kit.Column(12, provider, model, effort, Kit.Split(catalog, reload));
        panel.Width = 300;
        string modelsKey = "", effortsKey = "";
        void Sync()
        {
            if (state is not { } c) return;
            busy = true;
            provider.SelectedIndex = Array.IndexOf(Providers, c.Provider);
            var models = c.Models.Contains(c.Model) || c.Model.Length == 0 ? c.Models : [c.Model, .. c.Models];
            if (KeyedStack.Version(models) is var mk && mk != modelsKey) { modelsKey = mk; model.ItemsSource = models; }
            if (model.SelectedItem as string != c.Model) model.SelectedItem = c.Model;
            if (model.FocusState == FocusState.Unfocused) model.Text = c.Model;
            var efforts = c.Efforts.Contains(c.Effort) ? c.Efforts : [c.Effort, .. c.Efforts];
            if (KeyedStack.Version(efforts) is var ek && ek != effortsKey) { effortsKey = ek; effort.ItemsSource = efforts.Select(x => x.Length > 0 ? x : "模型默认").ToList(); }
            effort.SelectedIndex = efforts.IndexOf(c.Effort);
            catalog.Text = c.Catalog;
            reload.IsEnabled = !c.CatalogBusy;
            busy = false;
        }
        provider.SelectionChanged += (_, _) => { if (!busy && provider.SelectedIndex >= 0) _ = shell.Ask("setChat", new { provider = Providers[provider.SelectedIndex] }); };
        void SetModel(string value) { if (!busy && value.Trim().Length > 0 && value.Trim() != state?.Model) _ = shell.Ask("setChat", new { model = value.Trim() }); }
        model.SelectionChanged += (_, _) => { if (model.SelectedItem is string value) SetModel(value); };
        model.TextSubmitted += (_, e) => SetModel(e.Text);
        effort.SelectionChanged += (_, _) =>
        {
            if (busy || state is not { } c || effort.SelectedIndex < 0) return;
            var efforts = c.Efforts.Contains(c.Effort) ? c.Efforts : [c.Effort, .. c.Efforts];
            if (effort.SelectedIndex < efforts.Count && efforts[effort.SelectedIndex] != c.Effort) _ = shell.Ask("setChat", new { effort = efforts[effort.SelectedIndex] });
        };
        var flyout = new Flyout { Content = panel, Placement = FlyoutPlacementMode.Top };
        flyout.Closed += (_, _) => refreshModel = null;
        refreshModel = Sync;
        Sync();
        flyout.ShowAt(modelButton);
    }

    // ------------------------------------------------------------------ conversation

    void ShowTurns(ChatState c)
    {
        var rows = new List<(string, string, Func<UIElement>)>();
        // A plan's row also changes when the work sent out from it moves on.
        foreach (var turn in c.Turns) rows.Add(($"turn:{turn.Index}", KeyedStack.Version(turn, Progress(turn)), () => Turn(turn)));
        if (c.Live is { } live)
        {
            startedAt = live.StartedAt;
            rows.Add(("live", live.StartedAt.ToString(), () => Live(live)));
        }
        var now = string.Join("|", rows.Select(row => row.Item1).Prepend($"{project}|{c.Mode}|{c.History}|{c.Page}"));
        jump |= now != shownTurns;
        shownTurns = now;
        turns.Show(rows);
        foreach (var gone in strips.Keys.Where(index => c.Turns.All(t => t.Index != index)).ToList()) strips.Remove(gone);
        foreach (var turn in c.Turns) if (strips.TryGetValue(turn.Index, out var strip)) strip.Show(turn.Index.ToString(), Tags(turn));
        if (c.Live is { } reply && liveText != null && liveNow != null && liveClock != null)
        {
            // Streaming changes the text in place. It becomes formatted once, when the reply is complete.
            if (liveText.Text != reply.Response) liveText.Text = reply.Response;
            liveNow.Text = reply.Stopping ? "正在停止…" : reply.Now.Length > 0 ? reply.Now : "正在等待回复";
            liveClock.Text = Kit.Since(startedAt);
            tick.Start();
        }
        else tick.Stop();
        empty.Child = rows.Count > 0 ? null : c.Mode switch
        {
            "Ask" => Kit.Empty("\uE8BD", "问问这个项目", "回答时只看你给它的内容，不会改动任何文件。"),
            "Plan" => Kit.Empty("\uE9D5", "先看计划，再决定要不要改", "选中步骤并加入上下文，计划可以直接转入待办。"),
            _ => Kit.Empty("\uE82D", "从业务目标开始", "你会先看到目标、流程和验收条件。确认之后才会派工。"),
        };
        pager.Child = c.Pages <= 1 ? null : Pager(c);
    }

    StackPanel Pager(ChatState c)
    {
        var older = Kit.Ghost("\uE76B", "较早", () => shell.Ask("chatPage", new { page = c.Page + 1 }));
        var newer = Kit.Ghost("\uE76C", "较新", () => shell.Ask("chatPage", new { page = c.Page - 1 }));
        older.IsEnabled = c.Page < c.Pages - 1;
        newer.IsEnabled = c.Page > 0;
        var where = Kit.Hint($"{c.Pages - c.Page} / {c.Pages}", wrap: false);
        where.VerticalAlignment = VerticalAlignment.Center;
        var row = Kit.Row(4, older, where, newer);
        row.HorizontalAlignment = HorizontalAlignment.Center;
        return row;
    }

    static Border Bubble(string text)
    {
        var bubble = new Border
        {
            Style = Res.Style("UserBubbleStyle"), HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(40, 0, 0, 0),
            Child = Kit.Selectable(Res.Text(text)),
        };
        AutomationProperties.SetName(bubble, "你");
        return bubble;
    }

    static Border Reply(UIElement body) => new() { Style = Res.Style("AgentBubbleStyle"), Child = body, Margin = new Thickness(0, 0, 8, 0) };

    StackPanel Live(LiveTurn live)
    {
        liveText = Kit.Selectable(Res.Text(live.Response));
        liveNow = Kit.Hint("", wrap: true);
        liveClock = Kit.Mono("", wrap: false);
        liveClock.IsTextSelectionEnabled = false;
        liveClock.VerticalAlignment = VerticalAlignment.Center;
        AutomationProperties.SetLiveSetting(liveNow, AutomationLiveSetting.Polite);
        var badge = Kit.Wrap(Kit.Strong(live.Provider), Kit.Pill("accent", "执行中"), Kit.Pill("neutral", live.Actual.Length > 0 ? live.Actual : $"请求 {live.Requested}"));
        var panel = Kit.Column(8, Bubble(live.User), Reply(Kit.Column(8, Kit.Split(badge, liveClock), liveNow, liveText)));
        // The message just sent rises into place; the finished reply later takes its place without moving again.
        Moves.WhenShown(panel, () => Moves.Enter(panel, y: 12, milliseconds: (int)(Motion.Normal * 1000)));
        return panel;
    }

    readonly Dictionary<string, string> progressSaid = [];

    /// <summary>The requirement a current plan belongs to, as the host sums it up. Null when nothing was sent out from it yet.</summary>
    RequirementView? Progress(ChatTurn t) =>
        t.Proposal && t.Current && t.Requirement is { Length: > 0 } id
            ? shell.Host.Get<RequirementsState>("requirements")?.Items.FirstOrDefault(r => r.Id == id && r.Tasks.Count > 0)
            : null;

    /// <summary>
    /// Where the work sent out from this plan stands, without leaving the conversation: the requirement's state, how many
    /// acceptance items have passed, and each task with what it waits for. A task opens where its next step is taken.
    /// </summary>
    Border ProgressBlock(RequirementView r)
    {
        var head = Kit.Wrap(Kit.Hint("已派出"));
        if (r.Status is { } s)
        {
            head.Children.Add(Kit.Pill(s.Tone, s.Text));
            if (s.Passed is { } passed && s.Total > 0) head.Children.Add(Kit.Hint($"逐条验收 {passed}/{s.Total}"));
        }
        foreach (var child in head.Children.OfType<FrameworkElement>()) child.VerticalAlignment = VerticalAlignment.Center;
        var list = Kit.Column(4);
        foreach (var task in r.Tasks)
        {
            var name = task.Title is { Length: > 0 } title ? title : $"按第 {task.Version} 版派出的任务";
            // State, title, and what it waits for: the title gives way, so the state and the wait stay visible in a narrow pane.
            var line = new Grid { ColumnSpacing = 8 };
            line.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            line.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            line.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            var named = new TextBlock { Text = name, VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis };
            Grid.SetColumn(named, 1);
            Kit.Fill(line, Kit.Pill(task.Tone, task.State), named);
            if (task.Next is { Length: > 0 } next)
            {
                var wait = Kit.Tone("warn", next, wrap: false);
                wait.VerticalAlignment = VerticalAlignment.Center;
                Grid.SetColumn(wait, 2);
                line.Children.Add(wait);
            }
            var open = new Button { Content = line, Style = Res.Style("GhostButtonStyle"), HorizontalContentAlignment = HorizontalAlignment.Left, HorizontalAlignment = HorizontalAlignment.Stretch };
            AutomationProperties.SetName(open, $"{name} {task.State}{(task.Next is { Length: > 0 } n ? "，" + n : "")}");
            open.Click += (_, _) => shell.OpenTask(task.Task);
            list.Children.Add(open);
        }
        return Kit.Inset(Kit.Column(8, head, list));
    }

    StackPanel Turn(ChatTurn t)
    {
        var badge = Kit.Wrap(Kit.Strong(t.Provider));
        badge.Children.Add(t.Actual.Length > 0 ? Kit.Pill("neutral", t.Actual, "模型服务说这一轮用的型号")
            : Kit.Pill("neutral", $"选的是 {t.Requested}", "模型服务没有说实际用的型号，这里是你选的型号"));
        if (t.Failed) badge.Children.Add(Kit.Pill("danger", "未完成"));
        if (t.Proposal) badge.Children.Add(Kit.Pill(t.Current ? "success" : "neutral", $"{(t.Current ? "当前方案" : "历史方案")} · 第 {t.Version} 版"));
        else if (state?.History == true) badge.Children.Add(Kit.Pill("neutral", t.ModeName));
        var copy = Kit.IconButton("\uE8C8", "复制原文", () => shell.CopyText(t.Response, "已复制原文"));
        copy.VerticalAlignment = VerticalAlignment.Top;
        var body = Kit.Column(12, Kit.Split(badge, copy));
        if (t.Plan is { } plan)
        {
            body.Children.Add(Kit.Column(4, Kit.Hint("业务目标"), Kit.Selectable(Kit.Strong(plan.Goal))));
            body.Children.Add(Numbered("用户会怎么用", plan.Journey));
            body.Children.Add(Numbered("怎样算做好", plan.Acceptance));
        }
        else body.Children.Add(Markdown.View(t.Response, shell));
        strips.Remove(t.Index);
        if (Tags(t).Count > 0) body.Children.Add(strips[t.Index] = new TagStrip());
        if (t.Proposal && !t.Current) body.Children.Add(Kit.Hint("历史版本仅供查阅。"));
        if (Progress(t) is { } progress)
        {
            var block = ProgressBlock(progress);
            body.Children.Add(block);
            // The work moved on while the conversation was open: the summary lights up once.
            var said = KeyedStack.Version(progress.Status, progress.Tasks);
            // Turn numbers repeat across projects, so what was seen is kept per project.
            var seenKey = $"{project}|{t.Index}";
            if (progressSaid.TryGetValue(seenKey, out var before) && before != said && IsLoaded) Moves.WhenShown(block, () => Moves.Changed(block));
            progressSaid[seenKey] = said;
        }
        if (t.Usage is { Text.Length: > 0 } usage)
        {
            var spent = Kit.Hint($"这一轮的用量：{usage.Line}");
            if (usage.Line != usage.Text)
            {
                ToolTipService.SetToolTip(spent, usage.Text);
                AutomationProperties.SetHelpText(spent, usage.Text);
            }
            body.Children.Add(spent);
        }
        if (t.Proposal && t.Current)
        {
            async Task<bool> Dispatch()
            {
                var ok = await shell.Ask("prepareReview", new { proposal = (int?)t.Index });
                if (ok) shell.GoTo("todo");
                return ok;
            }
            // Once the plan has been sent out, sending it again is no longer the thing to do next, so it steps back.
            var sent = Progress(t) != null;
            body.Children.Add(Kit.Wrap(
                sent ? Kit.Secondary("\uE9D5", "审阅并派工", Dispatch) : Kit.Primary("\uE9D5", "审阅并派工", Dispatch),
                Kit.Secondary("\uE8BD", "提反馈", async () => { var ok = await shell.Ask("chatFeedback", new { index = (int?)t.Index }); if (ok) FocusInput(); return ok; }),
                Kit.Secondary("\uE710", "转入待办", () => ToTodos(t))));
        }
        return Kit.Column(8, Bubble(t.User), Reply(body));
    }

    /// <summary>
    /// Puts a proposal on the to-do list. A technical plan goes in by its steps; a business proposal goes in item by item, the
    /// same as choosing each one under its breakdown.
    /// </summary>
    async Task<bool> ToTodos(ChatTurn t)
    {
        if (t.Mode != "Business" || t.Plan is not { } plan) return await shell.Ask("importPlan", new { index = t.Index });
        if (plan.Work.Count == 0)
        {
            shell.ShowMessage("这份方案还没有分到角色的工作项，没有可以转入待办的内容。", error: true);
            return false;
        }
        // Adding an item that is already on the list changes nothing, so pressing this again finishes what an earlier press left.
        for (var item = 0; item < plan.Work.Count; item++)
            if (!await shell.Ask("importWork", new { index = t.Index, item })) return false;
        return true;
    }

    static StackPanel Numbered(string title, List<string> rows)
    {
        var panel = Kit.Column(4, Kit.Hint(title));
        for (var i = 0; i < rows.Count; i++)
        {
            var row = new Grid { ColumnSpacing = 8 };
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto, MinWidth = 16 });
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            var text = Kit.Selectable(Res.Text(rows[i]));
            Grid.SetColumn(text, 1);
            Kit.Fill(row, Res.Text($"{i + 1}.", "SecondaryTextStyle"), text);
            panel.Children.Add(row);
        }
        return panel;
    }

    List<TagItem> Tags(ChatTurn t)
    {
        var list = new List<TagItem>();
        var version = KeyedStack.Version(t);
        void Add(string id, string glyph, string name, int count, Func<UIElement> build) =>
            list.Add(new TagItem(id, glyph, name, count > 0 ? count.ToString() : "", "neutral", false, version, build));
        if (t.Plan is { Work.Count: > 0 } plan)
        {
            Add("work", "\uE912", "技术分解", plan.Work.Count, () => Work(t, plan));
            if (plan.Alternatives.Count > 0) Add("other", "\uE8AB", "备选方案", plan.Alternatives.Count, () => Numbered("", plan.Alternatives));
        }
        if (t.Diff is { } diff) Add("diff", "\uE8A5", "版本差异", diff.Count, () => Difference(diff));
        if (t.Steps.Count + t.Files.Count > 0 || t.Proposal)
            Add("sent", "\uE724", "发送范围", t.Steps.Count + t.Files.Count, () => Kit.Column(8,
                Kit.Hint($"请求模型 {t.Requested} · {(t.Effort.Length > 0 ? t.Effort : "默认强度")}"),
                Kit.Hint("所选步骤　" + (t.Steps.Count > 0 ? string.Join("、", t.Steps) : "无")),
                Kit.Hint("附件　" + (t.Files.Count > 0 ? string.Join("、", t.Files) : "无")),
                null));
        if (t.Evidence.Count > 0) Add("evidence", "\uE8A1", t.Proposal ? "执行证据" : "查阅记录", t.Evidence.Count, () => Kit.Mono(string.Join("\n", t.Evidence)));
        return list;
    }

    UIElement Work(ChatTurn t, PlanView plan)
    {
        var panel = Kit.Column(12);
        for (var i = 0; i < plan.Work.Count; i++)
        {
            var (work, item) = (plan.Work[i], i);
            var targets = Kit.Wrap();
            foreach (var id in work.Targets)
            {
                var at = Kit.Ghost("\uE707", id, () => { shell.Select([id]); shell.Reveal(id, "graph"); }, $"在全图中定位 {id}");
                at.IsEnabled = shell.Data?.Has(id) == true;
                targets.Children.Add(at);
            }
            if (work.Targets.Count == 0) targets.Children.Add(Kit.Hint("这一项还没有关联地图步骤。"));
            var row = Kit.Column(8, Kit.Wrap(Kit.Strong(work.Title), Kit.Role(work.Role), Kit.Pill(work.WritesMap ? "accent" : "neutral", work.WritesMap ? "会更新地图" : "不改地图")),
                Kit.Selectable(Res.Text(work.Detail, "SecondaryTextStyle")), targets,
                work.Files.Count > 0 ? Kit.Mono(string.Join("\n", work.Files)) : Kit.Hint("加入待办后，请填写允许修改的文件。"));
            if (t.Current) row.Children.Add(Kit.Ghost("\uE710", "只把这一项加入待办", () => shell.Ask("importWork", new { index = t.Index, item })));
            panel.Children.Add(row);
        }
        return panel;
    }

    static UIElement Difference(List<DiffLine> diff) => diff.Count == 0 ? Kit.Hint("此版内容相同。")
        : Kit.Fill(new StackPanel { Spacing = 0 }, diff.Select(line =>
            Kit.Selectable(Kit.Tone(line.Added ? "success" : "danger", $"{(line.Added ? "＋" : "－")} {line.Text}"))).ToArray());
}
