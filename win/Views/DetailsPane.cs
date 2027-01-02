using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;

namespace ArchMap.Views;

/// <summary>
/// Right-hand properties pane: what the selection is, where its code is, what it touches, and the change-note composer. For a
/// step also what agents are doing on it, its open questions, the decisions taken on it, its acceptance criteria and its
/// tests; for a module the run evidence kept on it.
/// </summary>
public sealed class DetailsPane : UserControl
{
    readonly IShell host;
    readonly ScrollViewer scroll;
    readonly StackPanel stack;
    readonly Border composerCard;
    // Writing a change note is not the first thing anyone does here; it opens when asked for, or when a note is half written.
    readonly Expander composerExpander;
    readonly ComboBox actionBox;
    readonly WrapPanel goalsPanel;
    readonly TextBox noteBox;
    readonly TextBlock preview;
    readonly Expander previewExpander;
    readonly Button copyButton, addButton;
    bool syncingComposer;
    readonly List<TextBlock> composerLabels = new();
    // the live part of the selected item, read again when the overlay or the board's filter changes; questions and evidence
    // are rebuilt only when their set changes, so a half-written answer survives the refresh
    MapData? bound;
    string? runFor;
    Border? statusHost, questionHost, answerNoticeHost, decisionsHost, proposalHost, proposalNoticeHost, testStatusHost, evidenceHost, tasksHost, requirementsHost;
    string requirementsKey = "";
    // The step the requirements were last shown for, and what each said then.
    string? requirementsFor;
    Dictionary<string, string>? requirementsSaid;
    // how many requirements the tags were last counted with, so a new one updates the count on the history tag
    int requirementCount = -1;
    // One row per kind of fact, each saying how it stands; the same rows as a task's sections.
    readonly SectionList tags = new();
    // Every rebuild of the pane also rebuilds what its open tags show.
    int generation;
    string questionKey = "", decisionsKey = "", proposalKey = "", evidenceKey = "";
    // criteria, test bindings and recent confirmations (map path | step/module id): kept through a reload
    readonly Dictionary<string, Dictionary<string, string>> criteriaDrafts = new(StringComparer.OrdinalIgnoreCase);
    readonly Dictionary<string, string> criteriaErrors = new(StringComparer.OrdinalIgnoreCase);
    readonly Dictionary<string, string> testDrafts = new(StringComparer.OrdinalIgnoreCase);
    readonly Dictionary<string, string> answerNotices = new(StringComparer.OrdinalIgnoreCase);
    readonly Dictionary<string, string> proposalNotices = new(StringComparer.OrdinalIgnoreCase);

    public DetailsPane(IShell host)
    {
        this.host = host;
        RunOverlay.Changed += ShowRun;
        RunOverlay.Answered += OnQuestionAnswered;
        RunOverlay.ProposalReviewed += OnProposalReviewed;
        stack = new StackPanel { Spacing = 0, Padding = new Thickness(16, 12, 16, 24) };
        scroll = new ScrollViewer { Content = stack, HorizontalScrollMode = ScrollMode.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Auto };
        Content = scroll;

        actionBox = new ComboBox { HorizontalAlignment = HorizontalAlignment.Stretch };
        actionBox.SelectionChanged += (_, _) =>
        {
            if (syncingComposer || actionBox.SelectedIndex < 0) return;
            host.State.Action = MapData.Actions[actionBox.SelectedIndex].Key;
            host.SaveStateLater();
            UpdatePreview();
        };
        goalsPanel = new WrapPanel { HorizontalSpacing = 8, VerticalSpacing = 8 };
        foreach (var g in MapData.Goals)
        {
            var t = new ToggleButton { Tag = g, Padding = new Thickness(12, 4, 12, 4) };
            t.Click += (_, _) =>
            {
                if (t.IsChecked == true) { if (!host.State.Goals.Contains(g)) host.State.Goals.Add(g); }
                else host.State.Goals.Remove(g);
                host.State.Goals = MapData.Goals.Where(host.State.Goals.Contains).ToList();
                host.SaveStateLater();
                UpdatePreview();
            };
            goalsPanel.Children.Add(t);
        }
        noteBox = new TextBox
        {
            AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 92, MaxHeight = 220,
        };
        ScrollViewer.SetVerticalScrollBarVisibility(noteBox, ScrollBarVisibility.Auto);
        // TextChanged can arrive after a close, project switch or Add to todo.
        // Capture the value synchronously and defer only the visual refresh.
        noteBox.TextChanging += (_, _) =>
        {
            if (syncingComposer) return;
            host.State.Note = noteBox.Text;
            host.SaveStateLater();
        };
        noteBox.TextChanged += (_, _) => { if (!syncingComposer) UpdatePreview(); };
        copyButton = new Button();
        copyButton.Click += (_, _) => host.CopyBrief();
        addButton = new Button();
        addButton.Click += (_, _) => _ = host.AddToTodo();
        preview = new TextBlock
        {
            FontFamily = (FontFamily)Application.Current.Resources["MonoFont"], FontSize = 12, TextWrapping = TextWrapping.Wrap,
            IsTextSelectionEnabled = true,
        };
        previewExpander = new Expander
        {
            HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch,
            Content = new ScrollViewer { Content = preview, MaxHeight = 360, HorizontalScrollMode = ScrollMode.Disabled },
        };
        previewExpander.Expanding += (_, _) => UpdatePreview(force: true);

        var composer = new StackPanel { Spacing = 8 };
        TextBlock Keep(TextBlock t) { composerLabels.Add(t); return t; }
        composer.Children.Add(Keep(Label("")));
        composer.Children.Add(actionBox);
        composer.Children.Add(Keep(Label("")));
        composer.Children.Add(goalsPanel);
        composer.Children.Add(Keep(Label("")));
        composer.Children.Add(noteBox);
        var buttons = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8, Margin = new Thickness(0, 8, 0, 0) };
        buttons.Children.Add(addButton);
        buttons.Children.Add(copyButton);
        composer.Children.Add(buttons);
        composer.Children.Add(previewExpander);
        composerExpander = new Expander
        {
            Content = composer, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch,
        };
        // The expander draws its own frame; a card around it would be a second one.
        composerCard = new Border { Child = composerExpander, Margin = new Thickness(0, 4, 0, 0) };

        SayComposer();
        ActualThemeChanged += (_, _) => { Restyle(); Rebuild(); };
        Loaded += (_, _) => Restyle();
        Tr.Changed += () => { SayComposer(); Rebuild(); };
    }

    /// <summary>The change-order composer's words, in the interface language; said again when it changes.</summary>
    void SayComposer()
    {
        syncingComposer = true;
        try
        {
            actionBox.ItemsSource = MapData.Actions.Select(a => a.Shown).ToList();
            actionBox.SelectedIndex = Math.Max(0, Array.FindIndex(MapData.Actions, a => a.Key == host.State.Action));
        }
        finally { syncingComposer = false; }
        foreach (var t in goalsPanel.Children.OfType<ToggleButton>()) t.Content = MapData.GoalShown((string)t.Tag);
        noteBox.PlaceholderText = Tr.T("details-what-s-wrong-now");
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(noteBox, Tr.T("details-notes"));
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(actionBox, Tr.T("details-how-change"));
        copyButton.Content = Row(Symbol.Copy, Tr.T("details-copy-change-order"));
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(copyButton, Tr.T("details-copy-change-order"));
        ToolTipService.SetToolTip(copyButton, Tr.T("details-copy-change-order-paste"));
        addButton.Content = Row(Symbol.Add, Tr.T("details-add-do"));
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(addButton, Tr.T("details-add-do"));
        ToolTipService.SetToolTip(addButton, Tr.T("details-add-do-list-hand"));
        previewExpander.Header = Tr.T("details-preview-change-order");
        composerExpander.Header = Tr.T("details-write-change-order");
        string[] labels = ["details-how-change", "details-goals-pick-any", "details-notes"];
        for (var i = 0; i < composerLabels.Count && i < labels.Length; i++) composerLabels[i].Text = Tr.T(labels[i]);
    }

    public bool ToggleTag(int index) => tags.Parent != null && tags.Toggle(index);

    void Restyle()
    {
        foreach (var t in composerLabels) t.Foreground = Res.Brush("TextFillColorSecondaryBrush", ActualTheme);
    }

    public void FocusFirst()
    {
        var first = FindFirst<Control>(stack, c => c.IsTabStop && c.IsEnabled && c.Visibility == Visibility.Visible);
        (first ?? actionBox).Focus(FocusState.Keyboard);
    }

    static T? FindFirst<T>(DependencyObject root, Func<T, bool> ok) where T : class
    {
        for (int i = 0; i < VisualTreeHelper.GetChildrenCount(root); i++)
        {
            var c = VisualTreeHelper.GetChild(root, i);
            if (c is T t && ok(t)) return t;
            if (FindFirst(c, ok) is T found) return found;
        }
        return null;
    }

    // ------------------------------------------------------------------ small builders

    static StackPanel Row(Symbol icon, string text)
    {
        var p = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        p.Children.Add(new SymbolIcon(icon) { RenderTransform = new ScaleTransform { ScaleX = 0.8, ScaleY = 0.8, CenterX = 10, CenterY = 10 } });
        p.Children.Add(new TextBlock { Text = text });
        return p;
    }

    TextBlock Caption(string text) => Res.Text(text, "AppCaptionTextBlockStyle", Res.Brush("TextFillColorSecondaryBrush", ActualTheme));
    TextBlock Label(string text)
    {
        var t = Res.Text(text, "AppCaptionTextBlockStyle", Res.Brush("TextFillColorSecondaryBrush", ActualTheme));
        t.Margin = new Thickness(0, 8, 0, 0);
        return t;
    }

    Border Card(UIElement child) => new()
    {
        Child = child, CornerRadius = new CornerRadius(8), BorderThickness = new Thickness(1), Padding = new Thickness(16),
        Margin = new Thickness(0, 16, 0, 0),
        Background = Res.Brush("CardBackgroundFillColorSecondaryBrush", ActualTheme),
        BorderBrush = Res.Brush("CardStrokeColorDefaultBrush", ActualTheme),
    };

    Border Chip(string text, Brush? fg = null)
    {
        return new Border
        {
            CornerRadius = new CornerRadius(4), Padding = new Thickness(8, 2, 8, 3),
            Background = Res.Brush("ControlFillColorSecondaryBrush", ActualTheme),
            BorderBrush = Res.Brush("ControlStrokeColorDefaultBrush", ActualTheme), BorderThickness = new Thickness(1),
            Child = new TextBlock { Text = text, FontSize = 12, Foreground = fg ?? Res.Brush("TextFillColorPrimaryBrush", ActualTheme) },
        };
    }

    Button LinkChip(string text, Action act, string? tip = null)
    {
        var b = new Button { Content = text, Padding = new Thickness(8, 2, 8, 3), FontSize = 12, MinHeight = 0 };
        b.Click += (_, _) => act();
        if (tip != null) ToolTipService.SetToolTip(b, tip);
        return b;
    }

    void Prop(Grid grid, string label, UIElement value)
    {
        var r = grid.RowDefinitions.Count;
        grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        var l = Caption(label);
        l.Margin = new Thickness(0, 3, 0, 0);
        Grid.SetRow(l, r);
        Grid.SetRow((FrameworkElement)value, r);
        Grid.SetColumn((FrameworkElement)value, 1);
        grid.Children.Add(l);
        grid.Children.Add(value);
    }

    // ------------------------------------------------------------------ content

    public void Rebuild()
    {
        generation++;
        stack.Children.Clear();
        var d = host.Data;
        Bind(d);
        runFor = null;
        statusHost = questionHost = answerNoticeHost = decisionsHost = proposalHost = proposalNoticeHost = testStatusHost = evidenceHost = tasksHost = requirementsHost = null;
        questionKey = decisionsKey = proposalKey = evidenceKey = requirementsKey = "";
        if (d == null) return;
        // Below the map, on a function: the pane is about that function.
        if (host.DrillLayer is { } layer && layer.TryGetProperty("kind", out var kind) && kind.GetString() == "function")
        {
            Function(layer);
            return;
        }
        var sel = host.Sel;
        if (sel.Count == 0)
        {
            stack.Children.Add(Res.Text(Tr.T("details-properties"), "AppSubtitleTextBlockStyle"));
            var hint = Caption(Tr.T("details-click-step-or-interface"));
            hint.Margin = new Thickness(0, 8, 0, 0);
            stack.Children.Add(hint);
            stack.Children.Add(Kit.Explain(Tr.T("details-how-do-i-select"), Tr.T("details-shift-click-select-run")));
            stack.Children.Add(Overview(d));
            return;
        }
        if (sel.Count == 1) Single(d, sel[0]);
        else
        {
            Multiple(d, sel);
            stack.Children.Add(Card(Reach(d, sel)));
        }
        stack.Children.Add(composerCard);
        UpdatePreview();
    }

    UIElement Overview(MapData d)
    {
        var p = new StackPanel { Spacing = 4 };
        p.Children.Add(Res.Text(d.Project, "AppBodyStrongTextBlockStyle"));
        if (!string.IsNullOrEmpty(d.Doc.Summary)) p.Children.Add(Caption(d.Doc.Summary!));
        // How many sections, steps and interfaces the map has is the page's subtitle; the card does not repeat it.
        foreach (var l in d.Lanes)
            p.Children.Add(Caption($"● {d.LaneName(l)}" + (string.IsNullOrEmpty(l.Note) ? "" : Tr.T("details-text", ("note", l.Note)))));
        return Card(p);
    }

    void Header(string chip, Brush chipBg, Brush chipFg, string title, string sub, bool uiSubtitle = false)
    {
        var g = new Grid { ColumnSpacing = 12 };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var c = new Border
        {
            CornerRadius = new CornerRadius(8), MinWidth = 44, Height = 44, Background = chipBg, Padding = new Thickness(8, 0, 8, 0), VerticalAlignment = VerticalAlignment.Top,
            Child = new TextBlock { Text = chip, FontWeight = FontWeights.SemiBold, FontSize = chip.Length > 4 ? 12 : 16, Foreground = chipFg, VerticalAlignment = VerticalAlignment.Center, HorizontalAlignment = HorizontalAlignment.Center },
        };
        var t = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        t.Children.Add(new TextBlock { Text = title, Style = Res.Style("AppSubtitleTextBlockStyle"), TextWrapping = TextWrapping.Wrap });
        var subtitle = Caption(sub);
        if (uiSubtitle) subtitle.TextReadingOrder = TextReadingOrder.UseFlowDirection;
        t.Children.Add(subtitle);
        Grid.SetColumn(t, 1);
        g.Children.Add(c);
        g.Children.Add(t);
        stack.Children.Add(g);
    }

    void Single(MapData d, string id)
    {
        var pal = Palette.For(ActualTheme);
        string? what;
        if (d.ById.TryGetValue(id, out var n))
        {
            var s = d.StageOf[id];
            var slot = d.Slot(s.Lane);
            Header(id, new SolidColorBrush(pal.LaneSoftColor(slot)), new SolidColorBrush(pal.LaneColor(slot)), n.Title,
                $"{Tr.Data(s.Id + " " + s.Name)} · {Tr.Data(d.LaneName(d.LaneOf(s.Lane)))}" + (string.IsNullOrEmpty(n.Group) ? "" : $" · {Tr.Data(n.Group)}"), uiSubtitle: true);
            what = n.What;
        }
        else
        {
            var m = d.ModById[id];
            Header(GraphLayout.ShortName(m), Res.Brush("SystemFillColorAttentionBackgroundBrush", ActualTheme),
                Res.Brush("AccentTextFillColorPrimaryBrush", ActualTheme), m.Name,
                Tr.T("details-interface-module", ("group", Tr.ModuleKindLabel(m.Group)), ("kind", Tr.ModuleKindLabel(m.Kind))) + (string.IsNullOrEmpty(m.Source) ? "" : Tr.T("details-from", ("source", m.Source))));
            what = m.What;
        }
        if (d.Team.Owners.TryGetValue(id, out var owners) && owners.Count > 0)
        {
            var roles = Kit.Wrap(owners.Select(role => Kit.Role(d.DisplayRole(role), Tr.T("todo-role-tip"))).ToArray());
            roles.Margin = new Thickness(0, 12, 0, 0);
            stack.Children.Add(roles);
        }
        if (!string.IsNullOrEmpty(what))
        {
            var text = Res.Text(what!);
            text.Margin = new Thickness(0, 12, 0, 0);
            text.IsTextSelectionEnabled = true;
            stack.Children.Add(text);
        }
        if (d.Signals is { } layer && layer.Steps.TryGetValue(id, out var sites))
        {
            var signals = Kit.Column(4, Kit.Strong(Tr.T("signals-title")));
            signals.Margin = new Thickness(0, 12, 0, 0);
            if (layer.Boundary is { } boundary && sites.Any(n => layer.Checks.ContainsKey(n.Id) || layer.Skipped.Contains(n.Id)))
                signals.Children.Add(SignalPanel.BoundarySummary(boundary));
            foreach (var site in sites.OrderByDescending(s => layer.Checks.GetValueOrDefault(s.Id)?.Any(t => t.Failed) == true)
                .ThenByDescending(s => layer.Checks.ContainsKey(s.Id) || layer.Skipped.Contains(s.Id))
                .ThenByDescending(s => layer.Values.ContainsKey(s.Id))
                .ThenByDescending(s => s.Frames.Length).ThenByDescending(s => s.Events.Length).Take(layer.Boundary == null ? 6 : 16))
            {
                var at = site.Hits.FirstOrDefault(site.Line);
                signals.Children.Add(Kit.Ghost(null, $"{site.Name} · {at}", () => host.OpenCodeAt(site.File, at), site.File));
                if (layer.Checks.ContainsKey(site.Id) || layer.Skipped.Contains(site.Id))
                    signals.Children.Add(SignalPanel.BoundaryDetails(layer, site));
                if (site.Missing) signals.Children.Add(Kit.Tone("warn", Tr.T("signals-missing")));
                if (layer.Values.TryGetValue(site.Id, out var values))
                    foreach (var sample in values.Take(4)) signals.Children.Add(Kit.Mono(sample.Display));
                foreach (var group in site.Events.GroupBy(e => (e.Kind, e.Key)).Take(6))
                {
                    var e = group.First();
                    var label = $"{SignalPanel.Kind(e.Kind)} · {e.Key}";
                    if (e.Kind is "read" or "write")
                    {
                        var lines = group.Select(item => item.Line).Distinct().Order().ToArray();
                        if (lines.Length > 1) label += $"  ×{lines.Length}";
                        signals.Children.Add(Kit.Ghost(null, label, () => _ = SignalPanel.Show(host, d, e.Key),
                            $"{site.File} · {string.Join(", ", lines.Take(16))}"));
                    }
                    else signals.Children.Add(Kit.Tone(e.Risk ? "warn" : "neutral", label));
                }
                foreach (var link in layer.Report.Edges.Where(e => e.From == site.Id).Take(4))
                {
                    var target = layer.Nodes[link.To];
                    signals.Children.Add(Kit.Ghost(null, $"→ {target.Name} · {SignalPanel.Kind(link.Kind)}", () =>
                    {
                        if (target.Steps is [var step]) { host.Select(new[] { step }); host.Reveal(step, "graph"); }
                        else host.OpenCodeAt(target.File, link.Target);
                    }, link.Label));
                }
            }
            stack.Children.Add(signals);
        }
        var overview = host.Host.Get<ProjectState>("project")?.MapState?.Overview;
        if (overview != null && overview.GetValueOrDefault(id) is not { Count: > 0 })
        {
            stack.Children.Add(Kit.Hint(Tr.T("overview-folder-only"), wrap: true));
        }
        else if (!host.Inside(id))
        {
            var enter = overview != null
                ? Kit.Secondary("\uE8B7", Tr.T("entry-open-map"), () => host.Enter(id), Tr.T("overview-choose-folder"))
                : Kit.Secondary("\uE8A7", d.IsStep(id) ? Tr.T("details-enter-step") : Tr.T("details-enter-interface"), () => host.Enter(id),
                    d.IsStep(id) ? Tr.T("details-see-functions-in-step") : Tr.T("details-see-functions-use-or"));
            enter.Margin = new Thickness(0, 12, 0, 0);
            stack.Children.Add(enter);
        }
        // A first map's stage says so until someone has looked at it; looking at it is one click here.
        if (d.StageOf.TryGetValue(id, out var stageOf) && host.Unreviewed.Contains(stageOf.Id))
        {
            var looked = Kit.Ghost("\uE73E", Tr.T("details-stage-reviewed", ("id", stageOf.Id)), () => _ = host.ReviewDraft(stageOf.Id), Tr.T("details-you-ve-looked-at"));
            var note = Kit.Column(4, Kit.Hint(Tr.T("details-draft-worked-out-from", ("id", stageOf.Id), ("name", stageOf.Name))), looked);
            note.Margin = new Thickness(0, 12, 0, 0);
            stack.Children.Add(note);
        }
        runFor = id;
        stack.Children.Add(answerNoticeHost = new Border());
        stack.Children.Add(proposalNoticeHost = new Border());
        tags.Margin = new Thickness(0, 16, 0, 0);
        stack.Children.Add(tags);
        ShowRun();
        if (d.IsStep(id)) stack.Children.Add(Neighbours(d, id));
    }

    /// <summary>
    /// A function below the map: where it is, which steps it belongs to, a way to open it, and its source as the code
    /// has it now.
    /// </summary>
    void Function(System.Text.Json.JsonElement layer)
    {
        var f = layer.GetProperty("function");
        string Str(System.Text.Json.JsonElement e, string name) =>
            e.TryGetProperty(name, out var v) && v.ValueKind == System.Text.Json.JsonValueKind.String ? v.GetString() ?? "" : "";
        int Int(System.Text.Json.JsonElement e, string name) =>
            e.TryGetProperty(name, out var v) && v.ValueKind == System.Text.Json.JsonValueKind.Number ? v.GetInt32() : 0;
        var file = Str(f, "file");
        var (line, end) = (Int(f, "line"), Int(f, "endLine"));
        Header(Tr.T("details-functions"), Res.Brush("SystemFillColorNeutralBackgroundBrush", ActualTheme), Res.Brush("TextFillColorSecondaryBrush", ActualTheme),
            Str(f, "short"), end > line ? Tr.T("details-lines", ("file", file), ("line", line), ("end", end)) : Tr.T("details-line", ("file", file), ("line", line)));
        var d = host.Data;
        var steps = f.TryGetProperty("steps", out var s) ? s.EnumerateArray().Select(x => x.GetString() ?? "").Where(x => x.Length > 0).ToList() : [];
        if (steps.Count > 0 && d != null)
        {
            var row = Kit.Wrap(steps.Select(id => (UIElement)Kit.Ghost("\uE707", $"{id} {d.Title(id)}", () => host.Reveal(id, "graph"), Tr.T("details-back-map-with-selected", ("id", id)))).ToArray());
            var owned = Kit.Column(4, Caption(Tr.T("details-belongs")), row);
            owned.Margin = new Thickness(0, 12, 0, 0);
            stack.Children.Add(owned);
        }
        else
        {
            var none = Kit.Hint(Tr.T("details-function-isn-t-in"));
            none.Margin = new Thickness(0, 12, 0, 0);
            stack.Children.Add(none);
        }
        var changed = Str(f, "changed") switch { "task" => Tr.T("details-agent-changing-function"), "work" => Tr.T("details-function-has-changes-not"), _ => "" };
        if (changed.Length > 0)
        {
            var note = Kit.Tone(Str(f, "changed") == "task" ? "accent" : "success", changed);
            note.Margin = new Thickness(0, 8, 0, 0);
            stack.Children.Add(note);
        }
        // What can be done with it: ask, hand it to any agent, or put it on the to-do list for the strict flow.
        var actions = Kit.Wrap(
            Kit.Primary("\uE8BD", Tr.T("details-ask"), () => _ = host.AskAboutFunction(f), Tr.T("details-ask-about-function-step")),
            Kit.Secondary("\uE8C8", Tr.T("details-copy-change-order"), () => host.CopyFunctionBrief(layer), Tr.T("details-copy-change-order-for")),
            Kit.Secondary("\uE710", Tr.T("details-add-do"), () => _ = host.AddFunctionTodo(f), Tr.T("details-add-do-list-under")),
            Kit.Ghost("\uE8A7", Tr.T("details-open-in-vs-code"), () => host.OpenCodeAt(file, line)));
        actions.Margin = new Thickness(0, 12, 0, 0);
        stack.Children.Add(actions);
        if (layer.TryGetProperty("callEvidence", out var checks) && Int(checks, "total") is var total && total > 0)
        {
            var title = Tr.T("drill-evidence", ("count", total));
            var fold = Kit.Disclosure(title, () =>
            {
                var list = Kit.Column(12);
                var entries = checks.GetProperty("entries");
                foreach (var entry in entries.EnumerateArray())
                {
                    var from = entry.GetProperty("from");
                    var to = entry.GetProperty("to");
                    var reason = Str(entry, "reason") switch {
                        "cross_language" => "drill-cross-language",
                        "rust_macro" => "drill-rust-macro",
                        "rust_method" => "drill-rust-method",
                        _ => "drill-rust-module"
                    };
                    var added = Str(entry, "via") == "rust_module";
                    var pair = Str(from, "name") + (added ? " → " : " · ") + Str(to, "name");
                    var row = Kit.Column(3, Kit.Strong(pair), Kit.Hint(Tr.T(reason)));
                    void Location(string label, string path, int at)
                    {
                        if (path.Length == 0 || at < 1) return;
                        var text = $"{Tr.T(label)} · {path} · {at}";
                        var button = Kit.Ghost(null, text, () => host.OpenCodeAt(path, at));
                        button.Content = Kit.Hint(text);
                        button.HorizontalAlignment = HorizontalAlignment.Stretch;
                        button.HorizontalContentAlignment = HorizontalAlignment.Left;
                        row.Children.Add(button);
                    }
                    var site = Int(entry, "line");
                    Location(site > 0 ? "drill-call-site" : "drill-definition", Str(from, "file"), site > 0 ? site : Int(from, "line"));
                    Location("drill-definition", Str(to, "file"), Int(to, "line"));
                    list.Children.Add(row);
                }
                if (total > entries.GetArrayLength())
                    list.Children.Add(Kit.Hint(Tr.T("drill-brief-more", ("more", total - entries.GetArrayLength()))));
                return list;
            });
            if (Int(checks, "unverified") is var pending && pending > 0)
                fold.Header = Kit.Column(2, Kit.Strong(title), Kit.Hint(Tr.T("drill-unverified", ("count", pending))));
            Microsoft.UI.Xaml.Automation.AutomationProperties.SetAutomationId(fold, "FunctionCallEvidence");
            Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(fold, title);
            fold.Margin = new Thickness(0, 12, 0, 0);
            stack.Children.Add(fold);
        }
        if (!layer.TryGetProperty("source", out var source) || source.ValueKind != System.Text.Json.JsonValueKind.Object) return;
        var first = Int(source, "first");
        var lines = source.GetProperty("lines").EnumerateArray().Select((l, i) => $"{first + i,5}  {l.GetString()}").ToList();
        var code = Kit.Code(string.Join("\n", lines), wrap: false);
        var scroller = new ScrollViewer
        {
            FlowDirection = FlowDirection.LeftToRight, Content = code, HorizontalScrollMode = ScrollMode.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
            VerticalScrollMode = ScrollMode.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Disabled, Padding = new Thickness(0, 0, 0, 12),
        };
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(scroller, Tr.T("details-code", ("str", Str(f, "short"))));
        var block = Kit.Column(8, Caption(Tr.T("details-code-2")), Kit.Inset(scroller));
        if (source.TryGetProperty("cut", out var cut) && cut.ValueKind == System.Text.Json.JsonValueKind.True)
            block.Children.Add(Kit.Hint(Tr.T("details-only-first-200-lines")));
        block.Margin = new Thickness(0, 16, 0, 0);
        stack.Children.Add(block);
    }

    /// <summary>Previous and next along the line.</summary>
    Grid Neighbours(MapData d, string id)
    {
        var (prev, next) = d.Around(new[] { id });
        var g = new Grid { ColumnSpacing = 8, Margin = new Thickness(0, 16, 0, 0) };
        g.ColumnDefinitions.Add(new ColumnDefinition());
        g.ColumnDefinitions.Add(new ColumnDefinition());
        Button Nav(Step? s, string label, int col)
        {
            var b = new Button { HorizontalAlignment = HorizontalAlignment.Stretch, IsEnabled = s != null, Padding = new Thickness(12, 8, 12, 8) };
            var showTitle = s != null && !string.IsNullOrWhiteSpace(s.Title) && s.Title.Trim() != s.Id;
            var text = s == null ? Tr.T("neighbour-none") : showTitle ? $"{Tr.Data(s.Id)} {Tr.Data(s.Title)}" : Tr.Data(s.Id);
            var title = new TextBlock { Text = text, TextTrimming = TextTrimming.CharacterEllipsis, TextReadingOrder = TextReadingOrder.UseFlowDirection };
            b.Content = Kit.Column(0, Caption(label), title);
            var name = s == null ? Tr.T(col == 0 ? "neighbour-no-previous" : "neighbour-no-next")
                : showTitle ? $"{label} {s.Id} {s.Title}" : $"{label} {s.Id}";
            Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(b, name);
            title.IsTextTrimmedChanged += (_, _) => ToolTipService.SetToolTip(b, title.IsTextTrimmed ? name : null);
            if (s != null) b.Click += (_, _) => { host.Select(new[] { s.Id }); host.Reveal(s.Id); };
            Grid.SetColumn(b, col);
            return b;
        }
        g.Children.Add(Nav(prev, Tr.T("details-previous-step"), 0));
        g.Children.Add(Nav(next, Tr.T("details-next-step"), 1));
        return g;
    }

    static Grid Facts()
    {
        var props = new Grid { ColumnSpacing = 12, RowSpacing = 8 };
        props.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(52) });
        props.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        return props;
    }

    /// <summary>Everything known about one item. Each tag shows a live count; problems open on their own once.</summary>
    List<TagItem> Tags(MapData d, string id)
    {
        var list = new List<TagItem>();
        void Add(string key, string glyph, string name, string count, Func<UIElement> build, string tone = "neutral", bool problem = false) =>
            list.Add(new TagItem(key, glyph, name, count, tone, problem, $"{generation}|{id}", build));

        var code = d.CodeOf(id);
        // A location in the older form is checked by name only; when the map check found nothing wrong with this step it
        // needs nothing from the person either (a first map is written this way), so only the others are counted.
        var stepProblem = d.Problems.Any(p => p.StartsWith(id + "：", StringComparison.Ordinal) || p.StartsWith(id + ": ", StringComparison.Ordinal) || p.StartsWith(id + " ·", StringComparison.Ordinal));
        var anchors = d.Doc.Resolved.Anchors
            .Where(a => a.OwnerId == id && a.Status != "verified" && !(a.Flags.Contains("legacy") && !stepProblem)).ToList();
        var proposals = RunOverlay.Proposals(d, all: true).Count(x => RunOverlay.ProposalTouches(x.Proposal, id));
        d.ById.TryGetValue(id, out var n);
        StepRun? run = null;
        if (n != null) RunOverlay.Steps(d).TryGetValue(id, out run);
        var asks = proposals + (run?.Questions.Count ?? 0);
        if (asks > 0) Add("asks", "\uE9CE", Tr.T("details-waiting-for-you"), Tr.T("details-text-2", ("asks", asks)), Asks, "warn", problem: true);
        // Verified anchors need nothing from the user, so only the others are counted.
        Add("code", "\uE943", Tr.T("details-code-2"), anchors.Count > 0 ? Tr.T("details-count", ("count", anchors.Count)) : code.Count == 0 ? Tr.T("details-no-code-marked") : Tr.T("todo-places", ("count", code.Count)),
            () => CodeTag(d, code, anchors), anchors.Count > 0 ? "warn" : "neutral");
        if (n != null)
        {
            var links = d.LinksOf(id).OrderBy(kv => Array.IndexOf(MapData.HowOrder, kv.Value.How)).ToList();
            if (links.Count > 0) Add("links", "\uE950", Tr.T("nav-modules"), Tr.T("details-text-3", ("count", links.Count)), () => Kit.Fill(new WrapPanel(), links.Select(kv =>
                LinkChip($"{d.Title(kv.Key)} · {MapData.HowShown(kv.Value.How)}", () => { host.Select(new[] { kv.Key }); host.Reveal(kv.Key); },
                    kv.Value.Auto ? Tr.T("details-found-automatically", ("at", kv.Value.At)) : Tr.T("details-written-in-map"))).ToArray()));
            var facts = new[] { n.Timing, n.State, n.Records }.Count(x => !string.IsNullOrEmpty(x)) + (n.Settings.Count > 0 ? 1 : 0);
            if (facts > 0) Add("facts", "\uE946", Tr.T("details-conditions"), Tr.T("details-facts", ("facts", facts)), () => StepFacts(n));
            var kind = run?.Kind;
            var working = host.Host.Get<TasksState>("tasks")?.Steps?.GetValueOrDefault(id)?.Count ?? 0;
            Add("work", "\uE99A", Tr.T("details-agent-work"), kind != null ? RunOverlay.Label(kind) : working > 0 ? Tr.T("details-working", ("working", working)) : Tr.T("details-none-2"), () => Work(n),
                kind is "failed" or "undetermined" or "returned" ? "danger" : kind != null ? "accent" : "neutral",
                problem: kind is "failed" or "undetermined" or "returned");
            var written = RunOverlay.Criteria.Count(c => !string.IsNullOrWhiteSpace(n.Criteria.GetValueOrDefault(c.Key)));
            var total = RunOverlay.Criteria.Length;
            Add("criteria", "\uE9D5", Tr.T("details-acceptance-criteria"), written == 0 ? Tr.T("details-not-written-yet") : written == total ? Tr.T("details-total", ("total", total)) : Tr.T("details-written", ("written", written), ("total", total)), () => CriteriaCard(d, n));
            Add("tests", "\uE9F9", Tr.T("compare-tests"), run?.Test is { } test ? RunOverlay.TestLabel(test) : n.Tests.Count == 0 ? Tr.T("tests-none") : Tr.T("details-text-3", ("count", n.Tests.Count)), () => TestsCard(n),
                run?.Test switch { "green" => "success", "red" => "danger", "stale" => "warn", _ => "neutral" }, problem: run?.Test is "red" or "stale");
            var changes = d.Doc.History.Count(h => h.Kind != "decision" && h.Ids.Contains(id));
            var decisions = RunOverlay.Decisions(d, id).Count;
            var requirements = requirementCount = RequirementsOf(id).Count;
            if (changes + decisions + requirements > 0) Add("history", "\uE81C", Tr.T("details-history"), Tr.T("details-count-2", ("count", changes + decisions + requirements)), () => HistoryTag(d, id));
        }
        else
        {
            var m = d.ModById[id];
            var users = d.Users[id];
            Add("users", "\uE950", Tr.T("details-used-by"), users.Count == 0 ? Tr.T("details-no-steps") : Tr.T("todo-steps", ("count", users.Count)), () => UsersTag(d, id, users));
            var facts = m.Config.Count + m.Pins.Count + m.Irq.Count + m.Dma.Count;
            if (facts > 0) Add("facts", "\uE946", Tr.T("details-settings"), Tr.T("details-facts", ("facts", facts)), () => ModuleFacts(m));
            var evidence = RunOverlay.Evidence(d, id).Count;
            Add("evidence", "\uE9D9", Tr.T("details-run-evidence"), evidence == 0 ? Tr.T("details-none-2") : Tr.T("details-evidence", ("evidence", evidence)), () => EvidenceCard(id));
        }
        if (n != null && host.ShowsTakeAlong)
        {
            // Before adding it to a new project: what taking it along means, worked out when asked.
            var known = takeAlong.GetValueOrDefault(TakeKey(d, id));
            Add("take", "\uE8B7", Tr.T("details-taking-brings"), known is { State: "ready" } t ? Tr.T("details-files", ("files", t.Files), ("lines", t.Lines)) : Tr.T("details-open-see"), () => TakeAlongCard(d, id));
        }
        var ids = new[] { id };
        var reach = d.Reach(ids, "down").Count + d.Reach(ids, "up").Count;
        Add("reach", "\uE81E", Tr.T("details-reach"), reach == 0 ? Tr.T("details-reaches-nothing-else") : Tr.T("details-reach-2", ("reach", reach)), () => Reach(d, ids));
        return list;
    }

    UIElement CodeTag(MapData d, List<string> code, List<AnchorDiagnostic> anchors)
    {
        var panel = new StackPanel { Spacing = 8 };
        foreach (var a in anchors)
        {
            var why = Caption(a.Reason);
            why.IsTextSelectionEnabled = true;
            panel.Children.Add(Kit.Column(4, Kit.Wrap(Kit.Pill("warn", RunPanels.AnchorStatus(a.Status))), why));
        }
        panel.Children.Add(code.Count > 0 ? CodeList(d, code) : Caption(Tr.T("details-no-code-location-recorded")));
        return panel;
    }

    readonly Dictionary<string, TakePreviewState> takeAlong = new();

    static string TakeKey(MapData d, string id) => $"{d.MapPath}|{System.Runtime.CompilerServices.RuntimeHelpers.GetHashCode(d)}|{id}";

    /// <summary>What a step would take along to a new project: files, lines, the steps it needs.</summary>
    UIElement TakeAlongCard(MapData d, string id)
    {
        var said = Caption(Tr.T("details-working-out"));
        var needs = new WrapPanel();
        var panel = Kit.Column(6, said, needs);
        void Show(TakePreviewState t)
        {
            if (t.State != "ready") { said.Text = t.Problem ?? Tr.T("details-can-be-worked-out"); return; }
            said.Text = Tr.T("details-files-2", ("files", t.Files), ("lines", t.Lines), ("t", t.Functions?.Count ?? 0)) + (t.Outside > 0 ? Tr.T("details-uses-outside", ("outside", t.Outside)) : "")
                + ((t.Needs?.Count ?? 0) > 0 ? Tr.T("details-also-needs-these-steps") : Tr.T("details-depends-on-no-other"));
            Kit.Fill(needs, (t.Needs ?? []).Select(s => LinkChip($"{s} {d.Title(s)}", () => { host.Select(new[] { s }); host.Reveal(s); }, null)).ToArray());
        }
        if (takeAlong.TryGetValue(TakeKey(d, id), out var known)) Show(known);
        else _ = Fill();
        async Task Fill()
        {
            var t = await host.TakeAlong(null, id);
            if (t == null) { said.Text = Tr.T("details-can-t-be-worked"); return; }
            if (t.State == "ready") takeAlong[TakeKey(d, id)] = t;
            Show(t);
        }
        return panel;
    }

    UIElement StepFacts(Step n)
    {
        var props = Facts();
        if (!string.IsNullOrEmpty(n.Timing)) Prop(props, Tr.T("details-timing"), Res.Text(n.Timing!));
        if (!string.IsNullOrEmpty(n.State)) Prop(props, Tr.T("details-state"), Res.Text(n.State!));
        if (n.Settings.Count > 0) Prop(props, Tr.T("details-settings-2"), Kit.Fill(new WrapPanel(), n.Settings.Select(s => Chip(s)).ToArray()));
        if (!string.IsNullOrEmpty(n.Records)) Prop(props, Tr.T("details-records"), Res.Text(n.Records!));
        return props;
    }

    UIElement ModuleFacts(Module m)
    {
        var props = Facts();
        if (m.Config.Count > 0)
            Prop(props, Tr.T("details-settings"), Kit.Fill(new StackPanel { Spacing = 4 }, m.Config.Take(24).Select(kv => Kit.Selectable(Res.Text($"{kv.Key} = {MapData.Str(kv.Value)}"))).ToArray()));
        if (m.Pins.Count > 0)
            Prop(props, Tr.T("details-pins"), Kit.Fill(new WrapPanel(), m.Pins.Select(p => Chip($"{MapData.Get(p, "pin")} {MapData.Get(p, "signal")}")).ToArray()));
        if (m.Irq.Count > 0) Prop(props, Tr.T("details-interrupts"), Res.Text(string.Join("\n", m.Irq.Select(q => Tr.T("details-priority", ("get", MapData.Get(q, "name")), ("get2", MapData.Get(q, "priority")))))));
        if (m.Dma.Count > 0) Prop(props, "DMA", Res.Text(string.Join("\n", m.Dma.Select(x => string.Join(" · ", x.Values.Select(MapData.Str))))));
        return props;
    }

    UIElement UsersTag(MapData d, string id, IEnumerable<(string Step, LinkInfo Info)> users)
    {
        var m = d.ModById[id];
        var props = Facts();
        WrapPanel Chips(IEnumerable<(string Id, string Text, string? Tip)> rows) => Kit.Fill(new WrapPanel(), rows.Select(r =>
            LinkChip(r.Text, () => { host.Select(new[] { r.Id }); host.Reveal(r.Id); }, r.Tip)).ToArray());
        var steps = users.OrderBy(u => d.Rank.GetValueOrDefault(u.Step)).Select(u => (u.Step, $"{u.Step} · {MapData.HowShown(u.Info.How)}", (string?)d.Title(u.Step))).ToList();
        Prop(props, Tr.T("library-kind-step"), steps.Count > 0 ? Chips(steps) : Caption(Tr.T("details-no-step-uses-yet")));
        if (m.Via.Count > 0) Prop(props, Tr.T("details-via"), Chips(m.Via.Select(v => (v, d.Title(v), (string?)null))));
        var devices = d.Modules.Where(x => x.Via.Contains(id)).ToList();
        if (devices.Count > 0) Prop(props, Tr.T("details-attached"), Chips(devices.Select(x => (x.Id, x.Name, (string?)null))));
        return props;
    }

    UIElement HistoryTag(MapData d, string id)
    {
        decisionsKey = requirementsKey = "";
        var panel = new StackPanel { Spacing = 8 };
        panel.Children.Add(requirementsHost = new Border());
        foreach (var h in d.Doc.History.Where(h => h.Kind != "decision" && h.Ids.Contains(id)).TakeLast(8).Reverse())
            panel.Children.Add(Kit.Column(4, Caption($"{h.At} {h.By}"), Kit.Selectable(Res.Text(h.Note ?? ""))));
        panel.Children.Add(decisionsHost = new Border());
        FillRun();
        ShowRequirements();
        return panel;
    }

    /// <summary>Opens one of the selected item's tags, for instance its questions when a waiting decision leads here.</summary>
    public void OpenTag(string key) => DispatcherQueue.TryEnqueue(() => App.Guard(() => tags.OpenTag(key)));

    List<RequirementView> RequirementsOf(string id) =>
        host.Host.Get<RequirementsState>("requirements")?.Items?.Where(r => r.Steps.Contains(id)).ToList() ?? [];

    /// <summary>
    /// The requirements raised on this step, newest first, each with the work sent out for it and where that work stands. A
    /// requirement is named by its goal; its tasks by what they are about.
    /// </summary>
    public void ShowRequirements()
    {
        if (runFor is not { } id) return;
        var rows = RequirementsOf(id);
        // The count on the history tag follows; the tag's content is not rebuilt by this.
        if (rows.Count != requirementCount && bound is { } map && map.ById.ContainsKey(id)) ShowRun();
        if (requirementsHost == null)
        {
            // Nothing is shown, so nothing was seen: coming back to this step later starts afresh.
            (requirementsFor, requirementsSaid) = (null, null);
            return;
        }
        string Said(RequirementView r) => KeyedStack.Version(r.Id, r.Goal, r.Version, r.Acceptance, r.Status,
            r.Tasks.Select(t => KeyedStack.Version(t.Task, t.Version, t.State, t.Tone, TaskNames.Of(t.Task))));
        var key = KeyedStack.Version(rows.Select(Said));
        // On the same step, a requirement that moved on lights up once; another step starts afresh.
        var place = $"{bound?.MapPath}|{id}";
        var before = requirementsFor == place ? requirementsSaid : null;
        requirementsFor = place;
        requirementsSaid = [];
        foreach (var r in rows) requirementsSaid[r.Id] = Said(r);
        if (key == requirementsKey && (rows.Count == 0) == (requirementsHost.Child == null)) return;
        requirementsKey = key;
        if (rows.Count == 0) { requirementsHost.Child = null; return; }
        var p = new StackPanel { Spacing = 16 };
        p.Children.Add(Res.Text(Tr.T("details-requirements", ("count", rows.Count)), "AppBodyStrongTextBlockStyle"));
        foreach (var r in rows)
        {
            var item = new StackPanel { Spacing = 8 };
            var card = new Border { CornerRadius = new CornerRadius(4), Padding = new Thickness(4), Margin = new Thickness(-4), Child = item };
            // A requirement that is new on this step, or that moved on, lights up once.
            if (before != null && (!before.TryGetValue(r.Id, out var was) || was != requirementsSaid[r.Id])) Moves.WhenShown(card, () => Moves.Changed(card));
            item.Children.Add(Kit.Wrap(Kit.Selectable(Kit.Strong(r.Goal)), Kit.Hint(Tr.T("details-version", ("version", r.Version)))));
            if (r.Status is { } status)
            {
                var state = Kit.Wrap(Kit.StatusPill(status.Tone, status.Text),
                    status.Passed is { } passed && status.Total > 0 ? Kit.Hint(Tr.T("details-item-by-item-review", ("passed", passed), ("total", status.Total))) : null);
                foreach (var child in state.Children.OfType<FrameworkElement>()) child.VerticalAlignment = VerticalAlignment.Center;
                item.Children.Add(state);
            }
            if (r.Acceptance.Count > 0)
            {
                var shown = r.Acceptance.Take(5).Select((text, i) => $"{i + 1}. {text}");
                var more = r.Acceptance.Count > 5 ? Tr.T("details-n-r", ("r", r.Acceptance.Count - 5)) : "";
                item.Children.Add(Kit.Column(4, Caption(Tr.T("details-acceptance-conditions")), Kit.Selectable(Kit.Hint(string.Join("\n", shown) + more))));
            }
            if (r.Tasks.Count == 0) item.Children.Add(Caption(Tr.T("details-not-dispatched-yet")));
            foreach (var t in r.Tasks)
            {
                // A task goes by what it is about. One the window cannot name yet is described by its version, never by its id.
                var name = TaskNames.Of(t.Task) is var titled && titled != t.Task ? Tr.T("details-version-2", ("version", t.Version), ("titled", Tr.Data(titled))) : Tr.T("details-task-dispatched-from-version", ("version", t.Version));
                var line = Kit.Hint(name, wrap: false, ui: true);
                line.TextTrimming = TextTrimming.CharacterEllipsis;
                var open = Kit.Ghost("\uE8A7", Tr.T("details-view-task"), () => host.OpenTask(t.Task));
                Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(open, Tr.T("details-view-task-2", ("name", Tr.PlainDisplay(name)), ("state", t.State)));
                item.Children.Add(Kit.Split(Kit.Wrap(Kit.Pill(t.Tone, t.State), line), open));
            }
            p.Children.Add(card);
        }
        requirementsHost.Child = p;
    }

    UIElement Asks()
    {
        questionKey = proposalKey = "";
        var panel = Kit.Column(8, questionHost = new Border(), proposalHost = new Border());
        FillRun();
        return panel;
    }

    UIElement Work(Step n)
    {
        var panel = Kit.Column(12, tasksHost = new Border(), statusHost = new Border());
        FillRun();
        ShowTasks();
        return panel;
    }

    /// <summary>Host tasks that touch this step, so the step leads straight to its work.</summary>
    public void ShowTasks()
    {
        if (tasksHost == null || runFor is not { } id) return;
        var rows = host.Host.Get<TasksState>("tasks")?.Steps?.GetValueOrDefault(id) ?? [];
        tasksHost.Child = rows.Count == 0 ? null : Kit.Fill(new StackPanel { Spacing = 4 }, rows.Select(row =>
            Kit.Split(Kit.Wrap(Kit.Pill(row.Tone, row.State), Kit.Hint(TaskNames.Of(row.Task), wrap: false)), Kit.Ghost("\uE8A7", Tr.T("details-view-task"), () => host.OpenTask(row.Task)))).ToArray());
    }

    // ------------------------------------------------------------------ the agents' work on the selected item

    void Bind(MapData? d)
    {
        if (ReferenceEquals(bound, d)) return;
        if (bound != null) bound.Overlay.Changed -= OnOverlayChanged;
        bound = d;
        if (d != null) d.Overlay.Changed += OnOverlayChanged;
    }

    void OnOverlayChanged(object? sender, EventArgs e) => ShowRun();

    void OnQuestionAnswered(string mapPath, IReadOnlyList<string> steps, string message)
    {
        foreach (var step in steps) answerNotices[DraftKey(mapPath, step)] = message;
        if (bound != null && runFor is { } id && steps.Contains(id) &&
            string.Equals(Path.GetFullPath(bound.MapPath), Path.GetFullPath(mapPath), StringComparison.OrdinalIgnoreCase))
            ShowRun();
    }

    void OnProposalReviewed(string mapPath, IReadOnlyList<string> ids, string message)
    {
        foreach (var id in ids) proposalNotices[DraftKey(mapPath, id)] = message;
        if (bound != null && runFor is { } currentId && ids.Contains(currentId) &&
            string.Equals(Path.GetFullPath(bound.MapPath), Path.GetFullPath(mapPath), StringComparison.OrdinalIgnoreCase))
            ShowRun();
    }

    void ShowRun()
    {
        if (bound is not { } map || runFor is not { } item || !map.Has(item)) return;
        // Opening a tag builds its content, which then fills itself.
        tags.Show(item, Tags(map, item));
        FillRun();
    }

    void FillRun()
    {
        var d = bound;
        if (d == null || runFor is not { } id || !d.Has(id)) return;
        if (d.ById.TryGetValue(id, out var n))
        {
            RunOverlay.Steps(d).TryGetValue(id, out var run);
            if (statusHost != null) statusHost.Child = RunStatus(n, run);
            if (testStatusHost != null) testStatusHost.Child = TestStatus(n, run);
            var asked = run?.Questions ?? new List<(ActivityEvent Question, TaskActivity? Task)>();
            var key = string.Join("|", asked.Select(q => q.Question.Id));
            if (questionHost != null && key != questionKey)
            {
                questionKey = key;
                if (asked.Count == 0) questionHost.Child = null;
                else
                {
                    var p = new StackPanel { Spacing = 24 };
                    p.Children.Add(Res.Text(Tr.T("details-open-questions", ("count", asked.Count)), "AppBodyStrongTextBlockStyle"));
                    foreach (var (q, task) in asked) p.Children.Add(RunPanels.Question(() => host.Data, q, task, ActualTheme));
                    questionHost.Child = p;
                }
            }
            if (answerNoticeHost != null)
            {
                var noticeKey = DraftKey(d.MapPath, id);
                if (answerNotices.TryGetValue(noticeKey, out var notice))
                {
                    if (answerNoticeHost.Child is not InfoBar bar || bar.Message != notice)
                    {
                        var info = new InfoBar
                        {
                            Severity = InfoBarSeverity.Success, Title = Tr.T("details-answer-sent"), Message = notice,
                            IsOpen = true, IsClosable = true, Margin = new Thickness(0, 12, 0, 0),
                        };
                        info.Closed += (_, _) =>
                        {
                            answerNotices.Remove(noticeKey);
                            if (answerNoticeHost != null && ReferenceEquals(answerNoticeHost.Child, info))
                                answerNoticeHost.Child = null;
                        };
                        answerNoticeHost.Child = info;
                    }
                }
                else answerNoticeHost.Child = null;
            }
            if (decisionsHost != null)
            {
                var decisions = RunOverlay.Decisions(d, id);
                var dkey = string.Join("|", decisions.Select(h => $"{h.TaskId}:{h.At}:{h.Question}:{h.Answer}"));
                if (dkey != decisionsKey || (decisions.Count > 0 && decisionsHost.Child == null))
                {
                    decisionsKey = dkey;
                    decisionsHost.Child = decisions.Count == 0 ? null : DecisionsCard(id, decisions);
                }
            }
        }
        else if (evidenceHost != null)
        {
            var rows = RunOverlay.Evidence(d, id);
            var key = string.Join("|", rows.Select(r => $"{r.Task?.Id}:{r.Row.Id}"));
            if (key != evidenceKey || evidenceHost.Child == null)
            {
                evidenceKey = key;
                evidenceHost.Child = RunPanels.EvidenceList(rows, ActualTheme);
            }
        }
        if (proposalHost != null)
        {
            var pending = RunOverlay.Proposals(d, all: true).Where(x => RunOverlay.ProposalTouches(x.Proposal, id)).ToList();
            var pkey = string.Join("|", pending.Select(x => x.Proposal.Id));
            if (pkey != proposalKey)
            {
                proposalKey = pkey;
                if (pending.Count == 0) proposalHost.Child = null;
                else
                {
                    var p = new StackPanel { Spacing = 24 };
                    p.Children.Add(Res.Text(Tr.T("details-related-map-proposals-waiting", ("count", pending.Count)), "AppBodyStrongTextBlockStyle"));
                    foreach (var (proposal, task) in pending)
                        p.Children.Add(RunPanels.Proposal(() => host.Data, proposal, task, ActualTheme, items =>
                        {
                            _ = host.AddBaskets(items);
                        }));
                    proposalHost.Child = p;
                }
            }
        }
        if (proposalNoticeHost != null)
        {
            var noticeKey = DraftKey(d.MapPath, id);
            if (proposalNotices.TryGetValue(noticeKey, out var notice))
            {
                if (proposalNoticeHost.Child is not InfoBar bar || bar.Message != notice)
                {
                    var info = new InfoBar
                    {
                        Severity = InfoBarSeverity.Success, Title = Tr.T("details-proposal-handled"), Message = notice,
                        IsOpen = true, IsClosable = true, Margin = new Thickness(0, 12, 0, 0),
                    };
                    info.Closed += (_, _) =>
                    {
                        proposalNotices.Remove(noticeKey);
                        if (proposalNoticeHost != null && ReferenceEquals(proposalNoticeHost.Child, info))
                            proposalNoticeHost.Child = null;
                    };
                    proposalNoticeHost.Child = info;
                }
            }
            else proposalNoticeHost.Child = null;
        }
    }

    StackPanel TestStatus(Step n, StepRun? run)
    {
        var p = new StackPanel { Spacing = 4 };
        if (run?.Test is { } test)
        {
            p.Children.Add(Badge(RunOverlay.TestGlyph(test), RunOverlay.TestLabel(test), test));
            if (test == "stale") p.Children.Add(Caption(Tr.T("details-code-changed-so-old")));
            else if (test == "red") p.Children.Add(Caption(Tr.T("details-some-bound-tests-failed")));
            else if (test == "green") p.Children.Add(Caption(Tr.T("details-all-bound-tests-pass")));
        }
        else if (n.Tests.Count > 0) p.Children.Add(Caption(Tr.T("details-state-no-results-imported")));
        return p;
    }

    static void AcceptRevision(MapData map, string output)
    {
        var rev = output.Trim();
        if (rev.Length == 64 && rev.All(c => c is (>= '0' and <= '9') or (>= 'a' and <= 'f')))
            map.Doc.Revision = rev;
    }

    Border Badge(string glyph, string text, string tone)
    {
        var on = RunOverlay.OnTone(ActualTheme);
        var content = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 4 };
        content.Children.Add(new FontIcon { Glyph = glyph, FontSize = 12, Foreground = on });
        content.Children.Add(new TextBlock { Text = text, FontSize = 12, FontWeight = FontWeights.SemiBold, Foreground = on });
        return new Border
        {
            CornerRadius = new CornerRadius(12), Padding = new Thickness(8, 2, 8, 3), HorizontalAlignment = HorizontalAlignment.Left,
            Background = RunOverlay.Brush(tone, ActualTheme), Child = content,
        };
    }

    /// <summary>What agents do on this step now, as the board's filter shows it: state, claims and progress (the agents' own word), tests, checks.</summary>
    UIElement RunStatus(Step n, StepRun? run)
    {
        var p = new StackPanel { Spacing = 8 };
        if (run?.Kind is { } kind)
        {
            p.Children.Add(Badge(RunOverlay.Glyph(kind), RunOverlay.Label(kind), kind));
            if (run.Failed is { } f) p.Children.Add(Caption(Tr.T("details-review", ("result", RunOverlay.ResultLabel(f.Result)), ("checkLabel", RunOverlay.CheckLabel(f.Key)), ("reason", f.Reason))));
        }
        if (run is { Claims.Count: > 0 })
        {
            var claimLine = Caption(Tr.T("details-claimed-agent-says") + string.Join(Tr.T("list-sep"), run.Claims.Distinct()));
            claimLine.IsTextSelectionEnabled = true;
            p.Children.Add(claimLine);
        }
        if (!string.IsNullOrEmpty(run?.Progress))
        {
            var progressLine = Caption(Tr.T("details-latest-progress-agent-says") + run.Progress);
            progressLine.IsTextSelectionEnabled = true;
            p.Children.Add(progressLine);
        }
        if (run?.Test is { } test)
        {
            p.Children.Add(Badge(RunOverlay.TestGlyph(test), RunOverlay.TestLabel(test), test));
            if (test == "stale") p.Children.Add(Caption(Tr.T("details-code-changed-so-old-2")));
        }
        else if (n.Tests.Count > 0) p.Children.Add(Caption(Tr.T("details-no-results-imported-yet")));
        var checks = (run?.Checks ?? new()).GroupBy(c => c.Key).Select(g => g.Last()).ToList();
        if (checks.Count > 0) p.Children.Add(RunPanels.Checks(checks, ActualTheme, Tr.T("details-latest-review")));
        if (p.Children.Count == 0) p.Children.Add(Caption(Tr.T("details-no-agent-says-s")));
        return p;
    }

    /// <summary>The questions agents asked on this step and what the person answered: kept in the map's history, never trimmed.</summary>
    UIElement DecisionsCard(string id, IReadOnlyList<StepDecision> decisions)
    {
        var p = new StackPanel { Spacing = 12 };
        p.Children.Add(Res.Text(Tr.T("details-past-decisions", ("count", decisions.Count)), "AppBodyStrongTextBlockStyle"));
        foreach (var h in decisions)
        {
            var item = new StackPanel { Spacing = 4 };
            item.Children.Add(new TextBlock { Text = Tr.T("details-q") + h.Question, TextWrapping = TextWrapping.Wrap, FontSize = 14, IsTextSelectionEnabled = true });
            if (h.Options.Count > 0) item.Children.Add(Caption(Tr.T("details-options") + string.Join(" / ", h.Options)));
            item.Children.Add(new TextBlock
            {
                Text = Tr.T("details-text-4") + h.Answer, TextWrapping = TextWrapping.Wrap, FontSize = 14, FontWeight = FontWeights.SemiBold, IsTextSelectionEnabled = true,
            });
            var others = h.Ids.Where(x => x != id).ToList();
            var who = h.Agent == "human" ? Tr.T("details-your-note") : string.IsNullOrEmpty(h.Agent) ? Tr.T("details-question") : Tr.T("details-asked", ("provider", Kit.Provider(h.Agent)));
            var bits = new List<string> { who };
            var time = RunPanels.Time(h.At);
            if (time.Length > 0) bits.Add(time);
            // A task goes by what it is about; one the window cannot name is just "一个任务", never its id.
            if (!string.IsNullOrEmpty(h.TaskId)) bits.Add(TaskNames.Of(h.TaskId) is var named && named != h.TaskId ? Tr.T("details-asked-in-task", ("named", named)) : Tr.T("details-asked-in-task-2"));
            if (others.Count > 0) bits.Add(Tr.T("details-also-on", ("join", string.Join(Tr.T("list-sep"), others))));
            item.Children.Add(Caption(string.Join(" · ", bits)));
            p.Children.Add(item);
        }
        return p;
    }

    // a TextBox keeps line breaks as \r; the map keeps \n
    static string Lines(string text) => text.Replace("\r\n", "\n").Replace('\r', '\n');

    void Say(TextBlock note, string text, bool problem)
    {
        note.Text = text;
        note.Foreground = Res.Brush(problem ? "SystemFillColorCriticalBrush" : "TextFillColorSecondaryBrush", ActualTheme);
    }

    static string DraftKey(string mapPath, string stepId) => $"{Path.GetFullPath(mapPath)}|{stepId}";

    /// <summary>
    /// The step's acceptance criteria in four kinds, written to the map through archmap set-criteria against the revision the
    /// map was opened at. On a conflict or a failed write the text and reason stay (also through a reload).
    /// </summary>
    UIElement CriteriaCard(MapData d, Step n)
    {
        var key = DraftKey(d.MapPath, n.Id);
        var draft = criteriaDrafts.GetValueOrDefault(key);
        var lastError = criteriaErrors.GetValueOrDefault(key);
        var p = new StackPanel { Spacing = 8 };
        p.Children.Add(Kit.Explain(Tr.T("details-how-are-these-criteria"), Tr.T("details-they-re-written-on")));
        var boxes = new Dictionary<string, TextBox>();
        foreach (var (k, label, hint) in RunOverlay.Criteria)
        {
            var box = new TextBox
            {
                Header = label, PlaceholderText = hint, AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 52, MaxHeight = 160,
                Text = draft?.GetValueOrDefault(k) ?? n.Criteria.GetValueOrDefault(k) ?? "",
            };
            ScrollViewer.SetVerticalScrollBarVisibility(box, ScrollBarVisibility.Auto);
            // TextChanged also comes, late, for the text set here: only a real edit makes a draft
            box.TextChanged += (_, _) =>
            {
                if (boxes.Count < RunOverlay.Criteria.Length) return;
                var now = boxes.ToDictionary(kv => kv.Key, kv => Lines(kv.Value.Text));
                if (now.All(kv => kv.Value == Lines(n.Criteria.GetValueOrDefault(kv.Key) ?? "")))
                {
                    criteriaDrafts.Remove(key);
                    criteriaErrors.Remove(key);
                }
                else criteriaDrafts[key] = now;
            };
            boxes[k] = box;
            p.Children.Add(box);
        }
        var save = new Button { Content = Tr.T("details-save-acceptance-criteria") };
        var note = Caption("");
        if (lastError != null) Say(note, lastError, true);
        else if (draft != null) Say(note, Tr.T("details-there-are-changes-not"), false);
        save.Click += async (_, _) =>
        {
            var typed = boxes.ToDictionary(kv => kv.Key, kv => Lines(kv.Value.Text));
            if (host.Data is not { } map || !map.IsStep(n.Id) ||
                !string.Equals(Path.GetFullPath(map.MapPath), Path.GetFullPath(d.MapPath), StringComparison.OrdinalIgnoreCase))
            {
                var msg = Tr.T("details-map-changed-or-step");
                criteriaDrafts[key] = typed;
                criteriaErrors[key] = msg;
                Say(note, msg, true);
                return;
            }
            var criteria = typed.Where(kv => kv.Value.Trim().Length > 0).ToDictionary(kv => kv.Key, kv => kv.Value.Trim());
            save.IsEnabled = false;
            foreach (var b in boxes.Values) b.IsEnabled = false;
            criteriaErrors.Remove(key);
            Say(note, Tr.T("details-writing-map"), false);
            try
            {
                var rev = await Engine.EditAsync(d, map.MapPath, "set-criteria", new { step = n.Id, criteria });
                AcceptRevision(d, rev);
                if (!ReferenceEquals(map, d)) AcceptRevision(map, rev);
                n.Criteria = new Dictionary<string, string>(criteria);
                if (!ReferenceEquals(map, d) && map.ById.TryGetValue(n.Id, out var currentStep))
                    currentStep.Criteria = new Dictionary<string, string>(criteria);
                criteriaDrafts.Remove(key);
                criteriaErrors.Remove(key);
                Say(note, Tr.T("details-written-map-stays-after"), false);
            }
            catch (Exception e)
            {
                var msg = Tr.T("details-not-saved-what-you") + e.Message +
                    (e.Message.Contains("变更") || e.Message.Contains(Tr.T("engine-map-switched")) ? Tr.T("details-reload-press-save") : "");
                criteriaDrafts[key] = typed;
                criteriaErrors[key] = msg;
                Say(note, msg, true);
                if (!note.IsLoaded && runFor == n.Id && host.Data is { } now &&
                    string.Equals(Path.GetFullPath(now.MapPath), Path.GetFullPath(d.MapPath), StringComparison.OrdinalIgnoreCase))
                    Rebuild();
            }
            finally
            {
                save.IsEnabled = true;
                foreach (var b in boxes.Values) b.IsEnabled = true;
            }
        };
        p.Children.Add(save);
        p.Children.Add(note);
        return p;
    }

    /// <summary>The step's bound tests (JUnit case names) and where to import a report; the red, green or stale shows above.</summary>
    UIElement TestsCard(Step n)
    {
        var mapPath = host.Data?.MapPath;
        var key = mapPath != null ? DraftKey(mapPath, n.Id) : n.Id;
        var p = new StackPanel { Spacing = 8 };
        p.Children.Add(testStatusHost = new Border());
        var boundList = new StackPanel { Spacing = 4 };
        void RenderBound()
        {
            boundList.Children.Clear();
            boundList.Children.Add(Caption(n.Tests.Count == 0 ? Tr.T("details-no-tests-bound-yet")
                : Tr.T("details-count-3", ("count", n.Tests.Count))));
            foreach (var t in n.Tests)
                boundList.Children.Add(new TextBlock
                {
                    Text = t, FontFamily = (FontFamily)Application.Current.Resources["MonoFont"], FontSize = 12, TextWrapping = TextWrapping.Wrap,
                    IsTextSelectionEnabled = true,
                });
        }
        RenderBound();
        p.Children.Add(boundList);
        var bind = new TextBox
        {
            Header = Tr.T("details-bound-tests-one-per"), AcceptsReturn = true, TextWrapping = TextWrapping.NoWrap,
            MinHeight = 52, MaxHeight = 140, FontFamily = (FontFamily)Application.Current.Resources["MonoFont"], FontSize = 12,
            Text = testDrafts.GetValueOrDefault(key) ?? string.Join("\n", n.Tests),
        };
        bind.TextChanged += (_, _) =>
        {
            if (Lines(bind.Text) == string.Join("\n", n.Tests)) testDrafts.Remove(key);
            else testDrafts[key] = bind.Text;
        };
        var save = new Button { Content = Tr.T("details-save-bindings") };
        var report = new TextBox { Header = Tr.T("details-import-test-results"), PlaceholderText = Tr.T("details-junit-xml-file-in") };
        var import = new Button { Content = Tr.T("details-import") };
        var note = Caption("");
        save.Click += async (_, _) =>
        {
            if (host.Data is not { } map || !map.IsStep(n.Id) || map.MapPath != mapPath)
            {
                Say(note, Tr.T("details-map-changed-or-step"), true);
                return;
            }
            var tests = bind.Text.Split('\r', '\n').Select(l => l.Trim()).Where(l => l.Length > 0).Distinct().ToList();
            save.IsEnabled = false;
            Say(note, Tr.T("details-writing-map"), false);
            try
            {
                var rev = await Engine.EditAsync(map, map.MapPath, "bind-tests", new { step = n.Id, tests });
                AcceptRevision(map, rev);
                n.Tests = tests;
                testDrafts.Remove(key);
                RenderBound();
                ShowRun();
                Say(note, Tr.T("details-written-map"), false);
            }
            catch (Exception e) { Say(note, Tr.T("details-not-saved-what-you") + e.Message, true); }
            finally { save.IsEnabled = true; }
        };
        import.Click += async (_, _) =>
        {
            if (host.Data is not { } map) return;
            if (RunPanels.Relative(map, report.Text, out var why) is not { } file) { Say(note, why, true); return; }
            import.IsEnabled = false;
            Say(note, Tr.T("details-importing"), false);
            try
            {
                await Engine.QueryAsync(map.MapPath, ["--repo", map.Repo, "import-junit", "--file", file]);
                report.Text = "";
                Say(note, Tr.T("details-imported-refreshing-red-green"), false);
                _ = RunOverlay.RefreshAsync(map);
            }
            catch (Exception e) { Say(note, Tr.T("details-not-imported") + e.Message, true); }
            finally { import.IsEnabled = true; }
        };
        var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        row.Children.Add(save);
        p.Children.Add(bind);
        p.Children.Add(row);
        var importRow = new Grid { ColumnSpacing = 8 };
        importRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        importRow.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        import.VerticalAlignment = VerticalAlignment.Bottom;
        Grid.SetColumn(import, 1);
        importRow.Children.Add(report);
        importRow.Children.Add(import);
        p.Children.Add(importRow);
        p.Children.Add(note);
        FillRun();
        return p;
    }

    /// <summary>Logs, call traces, serial and CAN captures kept on a module: source, time and commit; each opens to its text.</summary>
    UIElement EvidenceCard(string id)
    {
        var p = new StackPanel { Spacing = 8 };
        evidenceKey = "";
        p.Children.Add(Caption(Tr.T("details-saved-with-time-was")));
        p.Children.Add(evidenceHost = new Border());
        p.Children.Add(RunPanels.AttachEvidence(() => host.Data, id, ActualTheme));
        FillRun();
        return p;
    }

    UIElement CodeList(MapData d, List<string> anchors)
    {
        var p = new StackPanel { Spacing = 4 };
        foreach (var a in anchors.Take(16))
        {
            var (file, name) = MapData.SplitAnchor(a);
            var g = new Grid();
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            var link = new HyperlinkButton { Padding = new Thickness(0, 4, 0, 4), HorizontalContentAlignment = HorizontalAlignment.Left };
            var lp = new StackPanel();
            lp.Children.Add(new TextBlock { Text = name.Length > 0 ? name : Path.GetFileName(file), FontFamily = (FontFamily)Application.Current.Resources["MonoFont"], FontSize = 14, TextTrimming = TextTrimming.CharacterEllipsis });
            lp.Children.Add(new TextBlock { Text = file, FontSize = 12, Foreground = Res.Brush("TextFillColorSecondaryBrush", ActualTheme), TextTrimming = TextTrimming.CharacterEllipsis });
            link.Content = lp;
            Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(link, Tr.T("details-open-code", ("a", a)));
            link.Click += (_, _) => host.OpenCode(a);
            ToolTipService.SetToolTip(link, Tr.T("details-open", ("fullPath", d.FullPath(file))));
            var copy = new Button
            {
                Content = new FontIcon { Glyph = "\uE8C8", FontSize = 14 }, Padding = new Thickness(8), Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent),
                BorderThickness = new Thickness(0), VerticalAlignment = VerticalAlignment.Center,
            };
            Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(copy, Tr.T("details-copy-code-location", ("a", a)));
            copy.Click += (_, _) => host.CopyText(d.FullPath(file) + (name.Length > 0 ? "  " + name : ""), Tr.T("details-code-location-copied"));
            ToolTipService.SetToolTip(copy, Tr.T("details-copy-code-location-2"));
            Grid.SetColumn(copy, 1);
            g.Children.Add(link);
            g.Children.Add(copy);
            p.Children.Add(g);
        }
        if (anchors.Count > 16) p.Children.Add(Caption(Tr.T("details-anchors", ("anchors", anchors.Count - 16))));
        return p;
    }

    void Multiple(MapData d, IReadOnlyList<string> sel)
    {
        var where = sel.Select(i => d.IsStep(i) ? $"{d.StageOf[i].Id} {d.StageOf[i].Name}" : Tr.T("nav-modules")).Distinct();
        Header(sel.Count.ToString(), Res.Brush("AccentFillColorDefaultBrush", ActualTheme), Res.Brush("TextOnAccentFillColorPrimaryBrush", ActualTheme),
            d.Label(sel), Tr.T("details-count-4", ("count", sel.Count), ("join", string.Join(Tr.T("list-sep"), where))) + (d.Contiguous(sel) ? Tr.T("details-one-continuous-run") : ""));
        var list = new StackPanel { Spacing = 4, Margin = new Thickness(0, 16, 0, 0) };
        foreach (var i in sel.Take(30))
        {
            var b = new HyperlinkButton { Content = $"{i}  {d.Title(i)}", Padding = new Thickness(0, 4, 0, 4) };
            b.Click += (_, _) => { host.Select(new[] { i }); host.Reveal(i); };
            list.Children.Add(b);
        }
        stack.Children.Add(list);
        // The stages of a first map among the selection that nobody has looked at yet, one click each.
        foreach (var st in sel.Where(d.IsStep).Select(i => d.StageOf[i]).DistinctBy(s => s.Id).Where(s => host.Unreviewed.Contains(s.Id)))
        {
            var looked = Kit.Ghost("\uE73E", Tr.T("details-stage-reviewed", ("id", st.Id)), () => _ = host.ReviewDraft(st.Id), Tr.T("details-you-ve-looked-at"));
            var note = Kit.Column(4, Kit.Hint(Tr.T("details-draft-worked-out-from", ("id", st.Id), ("name", st.Name))), looked);
            note.Margin = new Thickness(0, 12, 0, 0);
            stack.Children.Add(note);
        }
        var groups = d.CodeGroups(sel);
        if (groups.Count > 0)
        {
            var l = Label(Tr.T("details-code-count", ("count", groups.Count)));
            stack.Children.Add(l);
            stack.Children.Add(CodeList(d, groups.Select(kv => kv.Value.Count > 0 ? $"{kv.Key}:{string.Join(Tr.T("list-sep"), kv.Value)}" : kv.Key).ToList()));
        }
    }

    UIElement Reach(MapData d, IReadOnlyList<string> sel)
    {
        var p = new StackPanel { Spacing = 8 };
        p.Children.Add(Caption(Tr.T("details-trace-along-data-control")));
        var down = d.Reach(sel, "down").Count;
        var up = d.Reach(sel, "up").Count;
        var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        ToggleButton T(string glyph, string text, string dir, int n)
        {
            var t = new ToggleButton { IsChecked = host.TraceDir == dir, IsEnabled = n > 0 || host.TraceDir == dir };
            var c = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            c.Children.Add(new FontIcon { Glyph = glyph, FontSize = 14 });
            c.Children.Add(new TextBlock { Text = Tr.T("details-text-5", ("text", text), ("n", n)) });
            t.Content = c;
            Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(t, Tr.T("details-trace-n", ("text", text), ("n", n)));
            t.Click += (_, _) => host.SetTrace(dir);
            ToolTipService.SetToolTip(t, dir == "down" ? Tr.T("details-what-changing-would-reach") : Tr.T("details-what-depends-on-u"));
            return t;
        }
        row.Children.Add(T("\uE74B", Tr.T("details-downstream"), "down", down));
        row.Children.Add(T("\uE74A", Tr.T("details-upstream"), "up", up));
        p.Children.Add(row);
        if (host.TraceDir != null && host.Traced.Count > 0)
        {
            var byHop = host.Traced.GroupBy(kv => kv.Value).OrderBy(g => g.Key).Take(6);
            foreach (var g in byHop)
            {
                var ids = g.Select(kv => kv.Key).OrderBy(i => d.Rank.GetValueOrDefault(i)).ToList();
                p.Children.Add(Caption(Tr.T("details-level", ("key", g.Key), ("join", string.Join(Tr.T("list-sep"), ids.Take(12))), ("ids", (ids.Count > 12 ? Tr.T("details-in-all", ("count", ids.Count)) : "")))));
            }
        }
        return p;
    }

    // ------------------------------------------------------------------ composer

    public void SyncComposer()
    {
        syncingComposer = true;
        try
        {
            var st = host.State;
            actionBox.SelectedIndex = Math.Max(0, Array.FindIndex(MapData.Actions, a => a.Key == st.Action));
            foreach (var t in goalsPanel.Children.OfType<ToggleButton>()) t.IsChecked = st.Goals.Contains((string)t.Tag);
            if (noteBox.Text != st.Note) noteBox.Text = st.Note;
            // Anything already chosen for the change sheet opens it, not only a written note.
            if (st.Note.Length > 0 || st.Goals.Count > 0 || actionBox.SelectedIndex > 0) composerExpander.IsExpanded = true;
        }
        finally { syncingComposer = false; }
        UpdatePreview();
    }

    void UpdatePreview(bool force = false)
    {
        var enabled = host.Sel.Count > 0;
        copyButton.IsEnabled = addButton.IsEnabled = enabled;
        if (!force && !previewExpander.IsExpanded) return;
        var d = host.Data;
        preview.Text = d == null || !enabled ? "" : d.Brief(host.Sel, host.State.Action, host.State.Goals, host.State.Note);
    }
}
