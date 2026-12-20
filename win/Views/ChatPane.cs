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
    (string? Project, string Mode, bool History, int Page)? shownConversation;
    long? showingLive;

    public ChatPane(IShell shell)
    {
        this.shell = shell;
        IsTabStop = true;
        UseSystemFocusVisuals = false;
        for (var i = 0; i < Modes.Length; i++) modeBar.Items.Add(new SelectorBarItem());
        modeBar.SelectionChanged += (_, _) =>
        {
            var index = modeBar.SelectedItem == null ? -1 : modeBar.Items.IndexOf(modeBar.SelectedItem);
            if (!syncing && index >= 0 && state?.Mode != Modes[index]) _ = shell.Ask("setChat", new { mode = Modes[index] });
        };
        historyButton = new ToggleButton { Content = Kit.Icon("\uE81C"), Padding = new Thickness(8), BorderThickness = new Thickness(0), VerticalAlignment = VerticalAlignment.Center };
        historyButton.Click += (_, _) => _ = shell.Ask("setChat", new { history = historyButton.IsChecked == true });
        fresh = Kit.IconButton("\uE70F", "", () => _ = NewAsync());
        fresh.VerticalAlignment = VerticalAlignment.Center;
        var head = Kit.Split(modeBar, Kit.Row(0, historyButton, fresh), 4);
        head.Padding = new Thickness(4, 0, 4, 0);

        scroll = Kit.Scroll(turns, new Thickness(12, 8, 16, 12));
        // Show the start of the latest turn on open. Follow a streaming reply while the reader stays at the end, and
        // opening a tag never moves what they are reading.
        scroll.ViewChanged += (_, _) => follow = scroll.ScrollableHeight - scroll.VerticalOffset < 24;
        scroll.SizeChanged += (_, _) => AlignLatestIfReady();
        turns.SizeChanged += (_, _) =>
        {
            if (jump) { AlignLatestIfReady(); return; }
            if (!follow || state?.Live == null) return;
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
        ScrollViewer.SetVerticalScrollBarVisibility(input, ScrollBarVisibility.Auto);
        draftTimer = new(DispatcherQueue, TimeSpan.FromMilliseconds(500), SaveDraft);
        input.TextChanged += (_, _) => { if (!syncing) draftTimer.Restart(); ShowSend(); };
        input.LostFocus += (_, _) => SaveDraft();
        input.PreviewKeyDown += OnInputKey;

        var file = fileButton = Kit.IconButton("\uE723", "", () => { });
        file.Click += (_, _) => ShowFiles(file);
        var commands = commandsButton = Kit.IconButton("\uE756", "", () => { });
        commands.Click += (_, _) => ShowCommands(commands);
        modelButton = new Button { Content = modelText, Style = Res.Style("GhostButtonStyle"), MinHeight = 28, Padding = new Thickness(8, 4, 8, 4), HorizontalAlignment = HorizontalAlignment.Left };
        modelButton.Click += (_, _) => ShowModel();
        var scope = Kit.IconButton("\uE946", "", () => { });
        // What goes to the Agent is listed before sending, item by item with its size, and says whether the Agent can read more.
        // Opened in code, not through Button.Flyout, so a screen reader's or a keyboard's press opens it too. A second press closes it.
        scope.Click += (_, _) =>
        {
            if (scopeFlyout.IsOpen) scopeFlyout.Hide();
            else scopeFlyout.ShowAt(scope);
        };
        scopeButton = scope;
        sendButton = Kit.Secondary("\uE724", "", () => _ = SendAsync());
        stopButton = Kit.Secondary("\uE71A", "", () => shell.Ask("stopChat"));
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
        Content = grid;
        tick.Tick += (_, _) => { if (liveClock != null) liveClock.Text = Kit.Since(startedAt); };
        SayFrame();
        Tr.Changed += () => { SayFrame(); Refresh(); };
        ShowSend();
    }

    readonly Button fresh, fileButton, commandsButton;

    /// <summary>The pane's own words, in the interface language; said again when it changes.</summary>
    void SayFrame()
    {
        string[] modes = [Tr.T("chat-ask"), Tr.T("chat-technical-plan"), Tr.T("chat-requirement")];
        for (var i = 0; i < modes.Length && i < modeBar.Items.Count; i++) modeBar.Items[i].Text = modes[i];
        Kit.Name(historyButton, Tr.T("chat-show-every-conversation-in"));
        Kit.Name(fresh, Tr.T("chat-new-conversation"));
        AutomationProperties.SetName(input, Tr.T("chat-message-draft"));
        Kit.Name(fileButton, Tr.T("chat-add-project-file-or"));
        Kit.Name(commandsButton, Tr.T("chat-open-commands-or-type"));
        if (scopeButton != null) Kit.Name(scopeButton, Tr.T("chat-what-agent-gets-time"));
        Kit.Say(sendButton, "\uE724", Tr.T("chat-send"), Tr.T("chat-send-read-only-ctrl"));
        Kit.Say(stopButton, "\uE71A", Tr.T("chat-stop"));
        AutomationProperties.SetName(scroll, Tr.T("chat-conversation"));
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
        if (state is not { } c) { shownConversation = null; showingLive = null; turns.Clear(); strips.Clear(); tick.Stop(); ShowSend(); return; }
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
            input.PlaceholderText = c.FeedbackTo != null ? Tr.T("chat-say-how-plan-should") : c.Mode switch
            {
                "Ask" => Tr.T("chat-ask-about-project-answers"),
                "Plan" => Tr.T("chat-say-how-you-d"),
                _ => Tr.T("chat-in-your-own-words"),
            };
        }
        finally { syncing = false; }
        // Short enough to fit beside the other controls; the full setting stays in the accessible name.
        modelText.TextReadingOrder = TextReadingOrder.UseFlowDirection;
        var full = Tr.T("chat-text", ("providerName", c.ProviderName), ("c", (c.Model.Length > 0 ? c.Model : Tr.T("chat-choose-model-2"))), ("effortName", (c.Effort.Length > 0 ? Tr.T("model-effort-phrase", ("name", Kit.EffortName(c.Effort).ToLower(Tr.Culture))) : Tr.T("chat-default-reasoning-effort"))));
        // A model whose name already says whose it is (claude-…, gemini-…) does not repeat the provider in front of it.
        var named = c.Model.Length > 0 && c.Model.StartsWith(c.ProviderName + "-", StringComparison.OrdinalIgnoreCase);
        modelText.Text = c.Model.Length == 0 ? Tr.T("chat-choose-model", ("providerName", Tr.Data(c.ProviderName)), ("effortName", Kit.EffortName(c.Effort)))
            : $"{Tr.Data(named ? c.Model : c.ProviderName + " " + c.Model)} · {Kit.EffortName(c.Effort)}";
        AutomationProperties.SetName(modelButton, Tr.T("chat-model-settings", ("full", full)));
        ToolTipService.SetToolTip(modelButton, Tr.T("chat-choose-read-only-agent"));
        refreshModel?.Invoke();
        ShowScope(c);
        ShowContext(c);
        ShowTurns(c);
        ShowSend();
    }

    static string Lines(string text) => text.Replace("\r\n", "\n").Replace('\r', '\n');

    static string Size(int bytes)
    {
        // Chinese keeps the established KB display even above one MiB.
        var mb = bytes >= 1024 * 1024 && Tr.Current != "zh-CN";
        var divisor = mb ? 1024 * 1024 : bytes >= 1024 ? 1024 : 1;
        return (bytes / (double)divisor).ToString("0.#", Tr.Culture) + " " + Tr.T(mb ? "unit-mb" : divisor == 1 ? "unit-byte" : "unit-kb");
    }

    static string KindLabel(string kind) => kind switch
    {
        "step" => Tr.T("library-kind-step"),
        "neighbor" => Tr.T("chat-neighbors"),
        "criteria" => Tr.T("details-acceptance-criteria"),
        "decision" => Tr.T("chat-past-decisions"),
        "file" => Tr.T("chat-file"),
        _ => Tr.T("chat-other"),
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
            var summary = preview == null ? Tr.T("chat-what-agent-gets-time") : Tr.T("chat-what-agent-gets-time-2", ("count", preview.Items.Count), ("size", Size(preview.Total)));
            AutomationProperties.SetName(scopeButton, summary);
            ToolTipService.SetToolTip(scopeButton, summary);
        }
        // Rebuilt only when what it says changes, so someone reading it with the keyboard or a screen reader keeps their place.
        var key = KeyedStack.Version(Tr.Current, provider, access, preview);
        if (key == scopeKey) return;
        scopeKey = key;
        var who = Kit.Provider(provider);
        var lines = Kit.Column(8, Kit.Strong(Tr.T("chat-what-agent-gets-time")), Kit.Tone(access == "repo" ? "warn" : "neutral", access == "repo"
            ? Tr.T("chat-gets-what-s-listed", ("who", who))
            : Tr.T("chat-gets-only-what-s", ("who", who))));
        if (preview == null) lines.Children.Add(Kit.Hint(Tr.T("chat-once-you-pick-steps")));
        else
        {
            foreach (var item in preview.Items)
            {
                var name = Kit.Wrap(item.Secret ? Kit.Pill("danger", Tr.T("chat-looks-like-secret")) : null, Kit.Hint(KindLabel(item.Kind), wrap: false), Res.Text(item.Label));
                lines.Children.Add(Kit.Split(name, Kit.Hint(Size(item.Bytes), wrap: false)));
            }
            if (preview.Items.Count == 0) lines.Children.Add(Kit.Hint(Tr.T("chat-no-steps-or-files")));
            lines.Children.Add(Kit.Hint(Tr.T("chat-in-all-limit-over", ("size", Size(preview.Total)), ("size2", Size(preview.Limit)))));
            if (preview.Problem is { Length: > 0 } problem) lines.Children.Add(Kit.Selectable(Kit.Tone("danger", problem)));
        }
        lines.Children.Add(Kit.Hint(Tr.T("chat-message-body-draft-last")));
        scopeFlyout.Content = new Border { MaxWidth = 380, MaxHeight = 480, Child = Kit.Scroll(lines, new Thickness(0, 0, 12, 0)) };
    }

    public bool HasDraft => sending || input.Text.Length > 0;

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
        stopButton.Content = Kit.Label("\uE71A", live?.Stopping == true ? Tr.T("tasks-stopping") : Tr.T("chat-stop"));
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
            if (secrets.Count > 0 && !await shell.Confirm(Tr.T("chat-attachment-looks-like-holds"),
                    Tr.T("chat-has-what-looks-like", ("join", string.Join(Tr.T("list-sep"), secrets))), Tr.T("chat-send-anyway")))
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
        if (state?.Live != null && !await shell.Confirm(Tr.T("chat-start-new-conversation"), Tr.T("chat-reply-being-written-will"), Tr.T("chat-stop-start"))) return;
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
        foreach (var step in c.Steps) chips.Children.Add(Chip("\uE711", step, Tr.T("chat-remove-from-context", ("step", step)), () => _ = shell.Ask("chatContext", new { removeStep = step })));
        foreach (var file in c.Files) chips.Children.Add(Chip("\uE711", file, Tr.T("chat-remove-file", ("file", file)), () => _ = shell.Ask("chatContext", new { removeFile = file })));
        if (selected.Count > 0)
            chips.Children.Add(Chip("\uE710", shell.Data?.Label(selected) ?? "", Tr.T("chat-add-selected-steps-context"), async () =>
            {
                foreach (var id in selected) if (!await shell.Ask("chatContext", new { addStep = id })) return;
            }));
        // A problem with what would be sent (too large, a file that cannot be read) is said where the person types.
        var problem = c.Context?.Problem is { Length: > 0 } p ? Kit.Selectable(Kit.Tone("danger", p)) : null;
        context.Child = chips.Children.Count > 0 || problem != null ? Kit.Column(4, chips.Children.Count > 0 ? chips : null, problem) : null;
        feedback.Child = c.FeedbackTo == null ? null : Kit.Split(Kit.Tone("accent", Tr.T("chat-revising-current-plan-write")),
            Kit.Ghost(null, Tr.T("chat-cancel-feedback"), () => shell.Ask("chatFeedback", new { index = (int?)null })));
    }

    /// <summary>The map selection changed, so the "add selected" chip may too.</summary>
    public void SelectionChanged() { if (state is { } c) ShowContext(c); }

    void ShowFiles(FrameworkElement at)
    {
        var known = shell.Data is { } d
            ? d.Nodes.Select(n => n.Id).Concat(d.Modules.Select(m => m.Id)).SelectMany(d.CodeOf).Select(a => MapData.SplitAnchor(a).File).Distinct().Order().ToList()
            : [];
        var box = new AutoSuggestBox { PlaceholderText = Tr.T("chat-path-within-project"), Width = 300, QueryIcon = new SymbolIcon(Symbol.Add), ItemsSource = known.Take(12).ToList() };
        AutomationProperties.SetName(box, Tr.T("chat-project-file"));
        var flyout = new Flyout { Content = Kit.Column(8, Kit.Hint(Tr.T("chat-pick-file-map-knows")), box), Placement = FlyoutPlacementMode.Top };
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
        Add("\uE8BD", Tr.T("chat-ask"), () => _ = shell.Ask("setChat", new { mode = "Ask" }));
        Add("\uE9D5", Tr.T("chat-technical-plan"), () => _ = shell.Ask("setChat", new { mode = "Plan" }));
        // Business requirements lead to dispatch: they belong to the strict workflow, an extension.
        if (shell.Strict) Add("\uE82D", Tr.T("chat-requirement"), () => _ = shell.Ask("setChat", new { mode = "Business" }));
        menu.Items.Add(new MenuFlyoutSeparator());
        Add("\uE70F", Tr.T("chat-new-conversation"), () => _ = NewAsync());
        Add("\uE716", Tr.T("menu-roles"), () => _ = RolesDialog.ShowAsync(shell));
        menu.Closed += (_, _) => FocusInput();
        menu.ShowAt(at);
    }

    void ShowModel()
    {
        var busy = false;
        var provider = new ComboBox { Header = Tr.T("chat-read-only-agent"), ItemsSource = Providers.Select(Kit.Provider).ToList(), HorizontalAlignment = HorizontalAlignment.Stretch };
        var model = new ComboBox { Header = Tr.T("chat-model"), IsEditable = true, HorizontalAlignment = HorizontalAlignment.Stretch };
        var effort = new ComboBox { Header = Tr.T("tasks-reasoning-effort"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var catalog = Kit.Hint("");
        var reload = Kit.Ghost("\uE72C", Tr.T("chat-refresh-models"), () => shell.Ask("refreshModels"));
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
            if (KeyedStack.Version(efforts) is var ek && ek != effortsKey) { effortsKey = ek; effort.ItemsSource = efforts.Select(x => x.Length > 0 ? x : Tr.T("tasks-model-default")).ToList(); }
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

    public void OnPaneShown() => DispatcherQueue.TryEnqueue(AlignLatestIfReady);

    void AlignLatestIfReady()
    {
        if (!jump || scroll.ViewportHeight <= 0
            || turns.Children.LastOrDefault() is not FrameworkElement { ActualHeight: > 0 } latest) return;
        for (DependencyObject? parent = this; parent != null; parent = VisualTreeHelper.GetParent(parent))
            if (parent is UIElement { Visibility: Visibility.Collapsed }) return;
        jump = false;
        var y = latest.TransformToVisual(turns).TransformPoint(new Windows.Foundation.Point(0, 0)).Y;
        scroll.ChangeView(null, y, null, disableAnimation: true);
    }

    void ShowTurns(ChatState c)
    {
        var rows = new List<(string, string, Func<UIElement>)>();
        // A plan's row also changes when the work sent out from it moves on.
        foreach (var turn in c.Turns) rows.Add(($"turn:{turn.Index}", KeyedStack.Version(Tr.Current, turn, Progress(turn)), () => Turn(turn)));
        if (c.Live is { } live)
        {
            startedAt = live.StartedAt;
            rows.Add(("live", live.StartedAt.ToString(), () => Live(live)));
        }
        var conversation = (project, c.Mode, c.History, c.Page);
        var finishedAtEnd = !jump && shownConversation == conversation && showingLive.HasValue && c.Live == null && follow;
        if (shownConversation != conversation) jump = true;
        shownConversation = conversation;
        showingLive = c.Live?.StartedAt;
        turns.Show(rows);
        if (jump) OnPaneShown();
        else if (finishedAtEnd)
        {
            DispatcherQueue.TryEnqueue(() =>
            {
                if (shownConversation != conversation || showingLive.HasValue) return;
                scroll.UpdateLayout();
                scroll.ChangeView(null, double.MaxValue, null, disableAnimation: true);
            });
        }
        foreach (var gone in strips.Keys.Where(index => c.Turns.All(t => t.Index != index)).ToList()) strips.Remove(gone);
        foreach (var turn in c.Turns) if (strips.TryGetValue(turn.Index, out var strip)) strip.Show(turn.Index.ToString(), Tags(turn));
        if (c.Live is { } reply && liveText != null && liveNow != null && liveClock != null)
        {
            // Streaming changes the text in place. It becomes formatted once, when the reply is complete.
            if (liveText.Text != reply.Response) liveText.Text = reply.Response;
            liveNow.Text = reply.Stopping ? Tr.T("tasks-stopping") : reply.Now.Length > 0 ? reply.Now : Tr.T("chat-waiting-for-reply");
            liveClock.Text = Kit.Since(startedAt);
            tick.Start();
        }
        else tick.Stop();
        empty.Child = rows.Count > 0 ? null : c.Mode switch
        {
            "Ask" => Kit.Empty("\uE8BD", Tr.T("chat-ask-about-project"), Tr.T("chat-answers-look-only-at")),
            "Plan" => Kit.Empty("\uE9D5", Tr.T("chat-see-plan-first-then"), Tr.T("chat-pick-steps-add-them")),
            _ => Kit.Empty("\uE82D", Tr.T("chat-start-from-business-goal"), Tr.T("chat-you-ll-see-goal")),
        };
        pager.Child = c.Pages <= 1 ? null : Pager(c);
    }

    StackPanel Pager(ChatState c)
    {
        var older = Kit.Ghost("\uE76B", Tr.T("chat-earlier"), () => shell.Ask("chatPage", new { page = c.Page + 1 }));
        var newer = Kit.Ghost("\uE76C", Tr.T("chat-later"), () => shell.Ask("chatPage", new { page = c.Page - 1 }));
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
        AutomationProperties.SetName(bubble, Tr.T("tasks-you"));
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
        var badge = Kit.Wrap(Kit.Strong(live.Provider), Kit.Pill("accent", Tr.T("tasks-running")), Kit.Pill("neutral", live.Actual.Length > 0 ? live.Actual : Tr.T("chat-asked-for", ("requested", live.Requested))));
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
        var head = Kit.Wrap(Kit.Hint(Tr.T("chat-dispatched")));
        if (r.Status is { } s)
        {
            head.Children.Add(Kit.StatusPill(s.Tone, s.Text));
            if (s.Passed is { } passed && s.Total > 0) head.Children.Add(Kit.Hint(Tr.T("details-item-by-item-review", ("passed", passed), ("total", s.Total))));
        }
        foreach (var child in head.Children.OfType<FrameworkElement>()) child.VerticalAlignment = VerticalAlignment.Center;
        var list = Kit.Column(4);
        foreach (var task in r.Tasks)
        {
            var name = task.Title is { Length: > 0 } title ? title : Tr.T("details-task-dispatched-from-version", ("version", task.Version));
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
            AutomationProperties.SetName(open, Tr.T("chat-text-2", ("name", name), ("state", task.State), ("task", (task.Next is { Length: > 0 } n ? Tr.T("kit-duty-sep") + n : ""))));
            open.Click += (_, _) => shell.OpenTask(task.Task);
            list.Children.Add(open);
        }
        return Kit.Inset(Kit.Column(8, head, list));
    }

    StackPanel Turn(ChatTurn t)
    {
        var badge = Kit.Wrap(Kit.Strong(t.Provider));
        badge.Children.Add(t.Actual.Length > 0 ? Kit.Pill("neutral", t.Actual, Tr.T("chat-model-service-says-round"))
            : Kit.Pill("neutral", Tr.T("chat-chose", ("requested", t.Requested)), Tr.T("chat-model-service-didn-t")));
        if (t.Failed) badge.Children.Add(Kit.Pill("danger", Tr.T("chat-not-finished")));
        if (t.Proposal) badge.Children.Add(Kit.Pill(t.Current ? "success" : "neutral", Tr.T("chat-version", ("t", (t.Current ? Tr.T("chat-current-plan") : Tr.T("chat-past-plan"))), ("version", t.Version))));
        else if (state?.History == true) badge.Children.Add(Kit.Pill("neutral", t.ModeName));
        var copy = Kit.IconButton("\uE8C8", Tr.T("chat-copy-original-text"), () => shell.CopyText(t.Response, Tr.T("chat-original-text-copied")));
        copy.VerticalAlignment = VerticalAlignment.Top;
        var body = Kit.Column(12, Kit.Split(badge, copy));
        if (t.Plan is { } plan)
        {
            body.Children.Add(Kit.Column(4, Kit.Hint(Tr.T("chat-business-goal")), Kit.Selectable(Kit.Strong(plan.Goal))));
            body.Children.Add(Numbered(Tr.T("chat-how-people-will-use"), plan.Journey));
            body.Children.Add(Numbered(Tr.T("chat-what-counts-as-done"), plan.Acceptance));
        }
        else body.Children.Add(Markdown.View(t.Response, shell));
        strips.Remove(t.Index);
        if (Tags(t).Count > 0) body.Children.Add(strips[t.Index] = new TagStrip());
        if (t.Proposal && !t.Current) body.Children.Add(Kit.Hint(Tr.T("chat-past-versions-are-for")));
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
            var spent = Kit.Hint(Tr.T("chat-round-s-usage", ("line", usage.Line)));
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
                sent ? Kit.Secondary("\uE9D5", Tr.T("todo-review"), Dispatch) : Kit.Primary("\uE9D5", Tr.T("todo-review"), Dispatch),
                Kit.Secondary("\uE8BD", Tr.T("chat-give-feedback"), async () => { var ok = await shell.Ask("chatFeedback", new { index = (int?)t.Index }); if (ok) FocusInput(); return ok; }),
                Kit.Secondary("\uE710", Tr.T("chat-move-do"), () => ToTodos(t))));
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
            shell.ShowMessage(Tr.T("chat-plan-has-no-work"), error: true);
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
        var version = KeyedStack.Version(Tr.Current, t);
        void Add(string id, string glyph, string name, int count, Func<UIElement> build, string? pinTip = null) =>
            list.Add(new TagItem(id, glyph, name, count > 0 ? count.ToString() : "", "neutral", false, version, build, PinTip: pinTip));
        if (t.Plan is { Work.Count: > 0 } plan)
        {
            Add("work", "\uE912", Tr.T("chat-technical-breakdown"), plan.Work.Count, () => Work(t, plan), Tr.T("pin-breakdown"));
            if (plan.Alternatives.Count > 0) Add("other", "\uE8AB", Tr.T("chat-alternatives"), plan.Alternatives.Count, () => Numbered("", plan.Alternatives));
        }
        if (t.Diff is { } diff) Add("diff", "\uE8A5", Tr.T("chat-differences-between-versions"), diff.Count, () => Difference(diff));
        if (t.Steps.Count + t.Files.Count > 0 || t.Proposal)
            Add("sent", "\uE724", Tr.T("chat-what-was-sent"), t.Steps.Count + t.Files.Count, () => Kit.Column(8,
                Kit.Hint(Tr.T("chat-requested-model", ("requested", t.Requested), ("t", (t.Effort.Length > 0 ? t.Effort : Tr.T("tasks-default-effort"))))),
                Kit.Hint(Tr.T("chat-selected-steps") + (t.Steps.Count > 0 ? string.Join(Tr.T("list-sep"), t.Steps) : Tr.T("details-none"))),
                Kit.Hint(Tr.T("chat-attachments") + (t.Files.Count > 0 ? string.Join(Tr.T("list-sep"), t.Files) : Tr.T("details-none"))),
                null));
        if (t.Evidence.Count > 0) Add("evidence", "\uE8A1", t.Proposal ? Tr.T("chat-run-evidence") : Tr.T("chat-records-looked-at"), t.Evidence.Count, () => Kit.Mono(string.Join("\n", t.Evidence)));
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
                var at = Kit.Ghost("\uE707", id, () => { shell.Select(new[] { id }); shell.Reveal(id, "graph"); }, Tr.T("chat-find-on-map", ("id", id)));
                at.IsEnabled = shell.Data?.Has(id) == true;
                targets.Children.Add(at);
            }
            if (work.Targets.Count == 0) targets.Children.Add(Kit.Hint(Tr.T("chat-item-isn-t-tied")));
            var row = Kit.Column(8, Kit.Wrap(Kit.Strong(work.Title), Kit.Role(work.Role), Kit.Pill(work.WritesMap ? "accent" : "neutral", work.WritesMap ? Tr.T("todo-writes-map") : Tr.T("todo-keeps-map"))),
                Kit.Selectable(Res.Text(work.Detail, "SecondaryTextStyle")), targets,
                work.Files.Count > 0 ? Kit.Mono(string.Join("\n", work.Files)) : Kit.Hint(Tr.T("chat-after-adding-do-list")));
            if (t.Current) row.Children.Add(Kit.Ghost("\uE710", Tr.T("chat-add-only-item-do"), () => shell.Ask("importWork", new { index = t.Index, item })));
            panel.Children.Add(row);
        }
        return panel;
    }

    static UIElement Difference(List<DiffLine> diff) => diff.Count == 0 ? Kit.Hint(Tr.T("chat-version-same"))
        : Kit.Fill(new StackPanel { Spacing = 0 }, diff.Select(line =>
            Kit.Selectable(Kit.Tone(line.Added ? "success" : "danger", $"{(line.Added ? "＋" : "－")} {line.Text}"))).ToArray());
}
