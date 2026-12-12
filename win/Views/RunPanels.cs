using System.Text.Json;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;

namespace ArchMap.Views;

/// <summary>
/// Panels the graph, the properties pane, the interface list and the assistant pane share for the agents' work: answering a
/// question, reviewing a map proposal, the evidence kept on a module, the step-by-step acceptance and a task's map difference.
/// </summary>
internal static class RunPanels
{
    static readonly JsonSerializerOptions Indented = new(MapData.JsonOptions)
    {
        WriteIndented = true, Encoder = System.Text.Encodings.Web.JavaScriptEncoder.UnsafeRelaxedJsonEscaping,
    };

    static TextBlock Caption(string text, ElementTheme theme, string brush = "TextFillColorSecondaryBrush", bool ui = false) =>
        Res.Text(text, "AppCaptionTextBlockStyle", Res.Brush(brush, theme), ui: ui);

    static void Say(TextBlock note, string text, bool problem, ElementTheme theme)
    {
        note.Text = text;
        note.Foreground = Res.Brush(problem ? "SystemFillColorCriticalBrush" : "TextFillColorSecondaryBrush", theme);
    }

    static string Who(ActivityEvent e) =>
        e.SelfReport ? Tr.T("panels-agent-says", ("agent", e.Agent)) : e.Agent == "human" ? Tr.T("tasks-you") : e.Agent;

    public static string Time(string at) =>
        DateTimeOffset.TryParse(at, out var t) ? Tr.When(t.ToLocalTime()) : at;

    // ------------------------------------------------------------------ questions

    /// <summary>
    /// One pending question: what the agent asks and the options it offers; the person picks one or writes their own. The
    /// answer goes into the history of the map the question was asked on (a task's own map for a task), where where shows it.
    /// </summary>
    public static StackPanel Question(Func<MapData?> opened, ActivityEvent q, TaskActivity? task, ElementTheme theme)
    {
        var panel = new StackPanel { Spacing = 8 };
        var steps = RunOverlay.Strings(q.Data, "steps");
        panel.Children.Add(Caption(Tr.T("panels-asked", ("who", Tr.Data(Who(q))), ("join", string.Join(Tr.T("list-sep"), steps.Select(Tr.Data)))) + (task != null ? Tr.T("panels-task", ("of", Tr.Data(TaskNames.Of(task.Id)))) : "") +
            $" · {Time(q.At)}", theme, ui: true));
        var text = Res.Text(RunOverlay.Text(q.Data, "question"), "AppBodyStrongTextBlockStyle");
        text.IsTextSelectionEnabled = true;
        panel.Children.Add(text);
        var options = RunOverlay.Strings(q.Data, "options");
        var choices = new RadioButtons { MaxColumns = 1 };
        foreach (var o in options)
            choices.Items.Add(new RadioButton { Content = new TextBlock { Text = o, TextWrapping = TextWrapping.Wrap } });
        if (options.Count > 0) panel.Children.Add(choices);
        var own = new TextBox
        {
            PlaceholderText = options.Count > 0 ? Tr.T("panels-or-write-your-own") : Tr.T("panels-write-answer"), AcceptsReturn = true, TextWrapping = TextWrapping.Wrap,
            MinHeight = 56, MaxHeight = 160,
        };
        panel.Children.Add(own);
        var submit = new Button { Content = Tr.T("panels-answer-write-into-map") };
        var note = Caption("", theme);
        panel.Children.Add(submit);
        panel.Children.Add(note);
        void Ready() => submit.IsEnabled = own.Text.Trim().Length > 0 || choices.SelectedIndex >= 0;
        Ready();
        own.TextChanged += (_, _) =>
        {
            Ready();
            if (own.Text.Trim().Length > 0 && choices.SelectedIndex >= 0) choices.SelectedIndex = -1;
            else if (own.Text.Trim().Length == 0 && note.Text == Tr.T("panels-you-picked-option-also"))
                Say(note, "", false, theme);
        };
        choices.SelectionChanged += (_, _) =>
        {
            Ready();
            if (choices.SelectedIndex >= 0 && own.Text.Trim().Length > 0)
                Say(note, Tr.T("panels-you-picked-option-also"), false, theme);
            else if (note.Text == Tr.T("panels-you-picked-option-also"))
                Say(note, "", false, theme);
        };
        submit.Click += async (_, _) =>
        {
            var picked = choices.SelectedIndex >= 0 && choices.SelectedIndex < options.Count ? options[choices.SelectedIndex] : "";
            var answer = own.Text.Trim().Length > 0 ? own.Text.Trim() : picked;
            if (answer.Length == 0) { Say(note, Tr.T("panels-pick-option-first-or"), true, theme); return; }
            if (opened() is not { } map) { Say(note, Tr.T("panels-open-map-first"), true, theme); return; }
            submit.IsEnabled = own.IsEnabled = choices.IsEnabled = false;
            Say(note, Tr.T("panels-writing-map-history"), false, theme);
            try
            {
                var target = await RunOverlay.MapOf(map, task);
                var res = await Engine.AnswerAsync(target, q, answer);
                var questionText = RunOverlay.Text(q.Data, "question");
                if (task == null)
                {
                    if (res.ValueKind == JsonValueKind.String && res.GetString() is { Length: 64 } rev &&
                        rev.All(c => c is (>= '0' and <= '9') or (>= 'a' and <= 'f')))
                        target.Doc.Revision = rev;
                    target.Doc.History.Add(new HistoryEntry
                    {
                        Kind = "decision",
                        Ids = steps,
                        Agent = q.Agent,
                        Question = questionText,
                        Options = options,
                        Answer = answer,
                        At = DateTimeOffset.UtcNow.ToString("O"),
                        Note = $"{questionText} → {answer}",
                    });
                }
                var where = task == null ? Tr.T("panels-map-history") : Tr.T("panels-map-history-task", ("of", TaskNames.Of(task.Id)));
                var message = Tr.T("panels-written-from-now-on", ("where", where), ("answer", answer), ("join", string.Join(Tr.T("list-sep"), steps)));
                Say(note, message, false, theme);
                RunOverlay.NotifyAnswered(map.MapPath, steps, message);
                _ = RunOverlay.RefreshAsync(map);
            }
            catch (Exception e)
            {
                submit.IsEnabled = own.IsEnabled = choices.IsEnabled = true;
                Say(note, Tr.T("panels-not-written-map") + e.Message, true, theme);
            }
        };
        return panel;
    }

    // ------------------------------------------------------------------ map proposals

    static JsonElement JsonOf<T>(T value) => JsonSerializer.SerializeToElement(value, MapData.JsonOptions);

    static List<string> SplitLines(string text) =>
        text.Split('\r', '\n').Select(l => l.Trim()).Where(l => l.Length > 0).ToList();

    static StackPanel ProposalItemEditor(ProposalItem initial, ElementTheme theme, Action<ProposalItem> apply, Action<string> fail)
    {
        var box = new StackPanel { Spacing = 8, Margin = new Thickness(0, 4, 0, 4) };
        var jsonMode = RunOverlay.NeedsJsonEditor(initial);
        var modeButton = new Button { Content = jsonMode ? Tr.T("panels-edit-as-form") : Tr.T("panels-edit-json"), Padding = new Thickness(8, 2, 8, 3) };
        var formHost = new StackPanel { Spacing = 8 };
        var jsonBox = new TextBox
        {
            AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 96, MaxHeight = 260,
            FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 12,
            Text = JsonSerializer.Serialize(initial, Indented),
        };
        ScrollViewer.SetVerticalScrollBarVisibility(jsonBox, ScrollBarVisibility.Auto);
        Func<ProposalItem>? readForm = null;

        TextBox FieldBox(string header, string value, bool multi = false, bool mono = false, string? placeholder = null)
        {
            var tb = new TextBox
            {
                Header = header, Text = value, AcceptsReturn = multi,
                TextWrapping = multi && !mono ? TextWrapping.Wrap : TextWrapping.NoWrap,
                PlaceholderText = placeholder ?? "", HorizontalAlignment = HorizontalAlignment.Stretch,
            };
            if (multi) { tb.MinHeight = 52; tb.MaxHeight = 140; ScrollViewer.SetVerticalScrollBarVisibility(tb, ScrollBarVisibility.Auto); }
            if (mono) { tb.FontFamily = new FontFamily("Cascadia Mono, Consolas"); tb.FontSize = 12; }
            return tb;
        }

        void BuildForm(ProposalItem source)
        {
            formHost.Children.Clear();
            var op = source.Op ?? "";
            var keyBox = FieldBox(Tr.T("panels-difference-key-key"), source.Key ?? "");
            formHost.Children.Add(keyBox);
            var depsBox = FieldBox(Tr.T("panels-keys-differences-depends-on"), string.Join("\n", RunOverlay.FieldList(source, "depends_on")), multi: true, mono: true);
            if (op == "add_step")
            {
                var stageBox = FieldBox(Tr.T("panels-stage-stage"), RunOverlay.Field(source, "stage") ?? "");
                var idBox = FieldBox(Tr.T("panels-step-id-id"), source.Id ?? "");
                var titleBox = FieldBox(Tr.T("panels-title-title"), RunOverlay.Field(source, "title") ?? "");
                var whatBox = FieldBox(Tr.T("panels-what-does-what"), RunOverlay.Field(source, "what") ?? "", multi: true);
                var codeBox = FieldBox(Tr.T("panels-code-locations-one-per"), string.Join("\n", source.Code ?? new List<string>()), multi: true, mono: true);
                var modsBox = FieldBox(Tr.T("panels-modules-involved-optional-one"), string.Join("\n", RunOverlay.FieldList(source, "modules")), multi: true, mono: true);
                foreach (var c in new UIElement[] { stageBox, idBox, titleBox, whatBox, codeBox, modsBox, depsBox }) formHost.Children.Add(c);
                readForm = () =>
                {
                    var next = new ProposalItem { Key = keyBox.Text.Trim(), Op = "add_step", Id = idBox.Text.Trim(), Code = SplitLines(codeBox.Text) };
                    next.Fields["stage"] = JsonOf(stageBox.Text.Trim());
                    next.Fields["title"] = JsonOf(titleBox.Text.Trim());
                    next.Fields["what"] = JsonOf(whatBox.Text.Trim());
                    var mods = SplitLines(modsBox.Text);
                    if (mods.Count > 0) next.Fields["modules"] = JsonOf(mods);
                    var deps = SplitLines(depsBox.Text);
                    if (deps.Count > 0) next.Fields["depends_on"] = JsonOf(deps);
                    return next;
                };
            }
            else if (op == "add_module")
            {
                var idBox = FieldBox(Tr.T("panels-module-id-id"), source.Id ?? "");
                var nameBox = FieldBox(Tr.T("panels-name-name"), RunOverlay.Field(source, "name") ?? "");
                var kindBox = FieldBox(Tr.T("panels-kind-optional-kind"), RunOverlay.Field(source, "kind") ?? "");
                var groupBox = FieldBox(Tr.T("panels-group-optional-group"), RunOverlay.Field(source, "group") ?? "");
                var whatBox = FieldBox(Tr.T("panels-what-does-optional-what"), RunOverlay.Field(source, "what") ?? "", multi: true);
                var codeBox = FieldBox(Tr.T("panels-code-locations-optional-one"), string.Join("\n", source.Code ?? new List<string>()), multi: true, mono: true);
                var viaBox = FieldBox(Tr.T("panels-via-modules-optional-one"), string.Join("\n", RunOverlay.FieldList(source, "via")), multi: true, mono: true);
                foreach (var c in new UIElement[] { idBox, nameBox, kindBox, groupBox, whatBox, codeBox, viaBox, depsBox }) formHost.Children.Add(c);
                readForm = () =>
                {
                    var code = SplitLines(codeBox.Text);
                    var next = new ProposalItem { Key = keyBox.Text.Trim(), Op = "add_module", Id = idBox.Text.Trim(), Code = code.Count > 0 ? code : null };
                    next.Fields["name"] = JsonOf(nameBox.Text.Trim());
                    if (kindBox.Text.Trim().Length > 0) next.Fields["kind"] = JsonOf(kindBox.Text.Trim());
                    if (groupBox.Text.Trim().Length > 0) next.Fields["group"] = JsonOf(groupBox.Text.Trim());
                    if (whatBox.Text.Trim().Length > 0) next.Fields["what"] = JsonOf(whatBox.Text.Trim());
                    var via = SplitLines(viaBox.Text);
                    if (via.Count > 0) next.Fields["via"] = JsonOf(via);
                    var deps = SplitLines(depsBox.Text);
                    if (deps.Count > 0) next.Fields["depends_on"] = JsonOf(deps);
                    return next;
                };
            }
            else if (op == "retire")
            {
                var idBox = FieldBox(Tr.T("panels-step-id-retire-id"), source.Id ?? "");
                var destBox = FieldBox(Tr.T("panels-moved-destination"), RunOverlay.Field(source, "destination") ?? "");
                foreach (var c in new UIElement[] { idBox, destBox, depsBox }) formHost.Children.Add(c);
                readForm = () =>
                {
                    var next = new ProposalItem { Key = keyBox.Text.Trim(), Op = "retire", Id = idBox.Text.Trim() };
                    next.Fields["destination"] = JsonOf(destBox.Text.Trim());
                    var deps = SplitLines(depsBox.Text);
                    if (deps.Count > 0) next.Fields["depends_on"] = JsonOf(deps);
                    return next;
                };
            }
            else
            {
                var groups = new[] { "links", "loops", "handoff" };
                var currentGroup = RunOverlay.Field(source, "group");
                var groupBox = new ComboBox
                {
                    Header = Tr.T("panels-kind-flow-group"), ItemsSource = groups, HorizontalAlignment = HorizontalAlignment.Stretch,
                    SelectedIndex = Math.Max(0, Array.IndexOf(groups, currentGroup)),
                };
                var fromBox = FieldBox(Tr.T("panels-from-from"), RunOverlay.Field(source, "from") ?? "");
                var toBox = FieldBox(Tr.T("panels-text"), RunOverlay.Field(source, "to") ?? "");
                var labelBox = FieldBox(Tr.T("panels-label-label"), RunOverlay.Field(source, "label") ?? "");
                var removeBox = new CheckBox { Content = Tr.T("panels-remove-existing-flow-remove"), IsChecked = RunOverlay.Flag(source, "remove") };
                void SyncFlowKind()
                {
                    var handoff = (groupBox.SelectedItem as string) == "handoff";
                    toBox.Visibility = removeBox.Visibility = handoff ? Visibility.Collapsed : Visibility.Visible;
                }
                groupBox.SelectionChanged += (_, _) => SyncFlowKind();
                SyncFlowKind();
                foreach (var c in new UIElement[] { groupBox, fromBox, toBox, labelBox, removeBox, depsBox }) formHost.Children.Add(c);
                readForm = () =>
                {
                    var grp = (groupBox.SelectedItem as string) ?? "links";
                    var next = new ProposalItem { Key = keyBox.Text.Trim(), Op = "flow" };
                    next.Fields["group"] = JsonOf(grp);
                    next.Fields["from"] = JsonOf(fromBox.Text.Trim());
                    if (grp == "handoff")
                    {
                        next.Fields["label"] = JsonOf(labelBox.Text.Trim());
                    }
                    else
                    {
                        next.Fields["to"] = JsonOf(toBox.Text.Trim());
                        if (labelBox.Text.Trim().Length > 0) next.Fields["label"] = JsonOf(labelBox.Text.Trim());
                        if (removeBox.IsChecked == true) next.Fields["remove"] = JsonOf(true);
                    }
                    var deps = SplitLines(depsBox.Text);
                    if (deps.Count > 0) next.Fields["depends_on"] = JsonOf(deps);
                    return next;
                };
            }
        }

        void SyncMode()
        {
            formHost.Visibility = jsonMode ? Visibility.Collapsed : Visibility.Visible;
            jsonBox.Visibility = jsonMode ? Visibility.Visible : Visibility.Collapsed;
            modeButton.Content = jsonMode ? Tr.T("panels-edit-as-form") : Tr.T("panels-edit-json");
        }

        if (!jsonMode) BuildForm(initial);
        SyncMode();

        modeButton.Click += (_, _) =>
        {
            if (!jsonMode)
            {
                if (readForm != null) jsonBox.Text = JsonSerializer.Serialize(readForm(), Indented);
                jsonMode = true;
                SyncMode();
                return;
            }
            try
            {
                var parsed = JsonSerializer.Deserialize<ProposalItem>(jsonBox.Text, MapData.JsonOptions)
                    ?? throw new JsonException(Tr.T("panels-entry-empty"));
                if (RunOverlay.NeedsJsonEditor(parsed))
                {
                    fail(Tr.T("panels-entry-has-undefined-operation"));
                    return;
                }
                BuildForm(parsed);
                jsonMode = false;
                SyncMode();
            }
            catch (JsonException e) { fail(Tr.T("panels-json-can-t-be", ("message", e.Message))); }
        };

        var applyBtn = new Button { Content = Tr.T("panels-use-entry"), Style = Res.Style("AccentButtonStyle") };
        applyBtn.Click += (_, _) =>
        {
            try
            {
                var next = jsonMode || readForm == null
                    ? JsonSerializer.Deserialize<ProposalItem>(jsonBox.Text, MapData.JsonOptions) ?? throw new JsonException(Tr.T("panels-entry-empty"))
                    : readForm();
                apply(next);
            }
            catch (JsonException e) { fail(Tr.T("panels-entry-can-t-be", ("message", e.Message))); }
        };

        var actions = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        actions.Children.Add(applyBtn);
        actions.Children.Add(modeButton);
        box.Children.Add(formHost);
        box.Children.Add(jsonBox);
        box.Children.Add(actions);
        return box;
    }

    /// <summary>
    /// A pending map proposal: each difference can be changed or dropped, then the set approved or rejected. While the set
    /// would not pass archmap's own check the approve button stays off with the reasons. Approved differences go to the
    /// change list, one item each, and acceptance later checks each was carried out. Edits sync live to the graph's dashed
    /// preview and to any other open panel showing this proposal.
    /// </summary>
    public static StackPanel Proposal(Func<MapData?> opened, ActivityEvent p, TaskActivity? task, ElementTheme theme,
        Action<List<Basket>> approved, Func<bool, List<ProposalItem>, Task<bool>>? submit = null)
    {
        var panel = new StackPanel { Spacing = 8 };
        var items = RunOverlay.ProposalItems(p);
        var name = RunOverlay.Text(p.Data, "proposal");
        var version = RunOverlay.ProposalVersion(p);
        panel.Children.Add(Res.Text(Tr.T("panels-map-difference-proposal", ("name", Tr.Data(name))) + (version > 0 ? Tr.T("panels-version", ("version", version)) : ""), "AppBodyStrongTextBlockStyle", ui: true));
        panel.Children.Add(Caption(Tr.T("panels-submitted-on", ("who", Tr.Data(Who(p))), ("join", string.Join(Tr.T("list-sep"), RunOverlay.Strings(p.Data, "steps").Select(Tr.Data)))) +
            (task != null ? Tr.T("panels-task", ("of", Tr.Data(TaskNames.Of(task.Id)))) : "") + $" · {Time(p.At)}", theme, ui: true));
        var list = new StackPanel { Spacing = 8 };
        var problems = Caption("", theme, "SystemFillColorCriticalBrush");
        var approve = new Button { Content = Tr.T("panels-approve") };
        var reject = new Button { Content = Tr.T("panels-reject") };
        var reset = new Button { Content = Tr.T("panels-restore-original-proposal"), Visibility = Visibility.Collapsed };
        var buttons = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        buttons.Children.Add(approve);
        buttons.Children.Add(reject);
        buttons.Children.Add(reset);
        var note = Caption("", theme);
        panel.Children.Add(list);
        panel.Children.Add(problems);
        panel.Children.Add(buttons);
        panel.Children.Add(note);
        // the map the proposal was made on: archmap checks it against that map, so the button does too
        MapData? target = task == null ? opened() : null;
        string? loadError = null;
        var done = false;
        var busy = false;
        var draftGen = RunOverlay.DraftGeneration;

        void Check()
        {
            var issues = target == null
                ? new List<string> { loadError ?? Tr.T("panels-reading-map-proposal-s") }
                : RunOverlay.Validate(target, items);
            problems.Text = issues.Count == 0 ? "" : Tr.T("panels-can-t-approve") + string.Join(Tr.T("assembly-warning-sep"), issues);
            problems.Visibility = issues.Count == 0 ? Visibility.Collapsed : Visibility.Visible;
            approve.IsEnabled = !done && !busy && target != null && issues.Count == 0;
            reject.IsEnabled = !done && !busy;
            reset.Visibility = !done && RunOverlay.HasProposalDraft(p.Id) ? Visibility.Visible : Visibility.Collapsed;
            reset.IsEnabled = !done && !busy;
        }

        void Render()
        {
            list.Children.Clear();
            if (items.Count == 0) list.Children.Add(Caption(Tr.T("panels-every-difference-has-been"), theme));
            for (var k = 0; k < items.Count; k++)
            {
                var index = k;
                var item = items[k];
                var row = new Grid { ColumnSpacing = 4 };
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
                var labelBox = new StackPanel { Spacing = 4, VerticalAlignment = VerticalAlignment.Center };
                labelBox.Children.Add(new TextBlock
                {
                    Text = Tr.T("panels-text-2", ("key", item.Key), ("describe", RunOverlay.Describe(item))), TextWrapping = TextWrapping.Wrap, FontSize = 14,
                    IsTextSelectionEnabled = true,
                });
                var detailText = RunOverlay.ProposalDetail(item);
                if (detailText.Length > 0)
                {
                    var detailLine = Caption(detailText, theme);
                    detailLine.IsTextSelectionEnabled = true;
                    labelBox.Children.Add(detailLine);
                }
                var edit = new Button { Content = Tr.T("panels-edit"), Padding = new Thickness(8, 2, 8, 3), IsEnabled = !done, VerticalAlignment = VerticalAlignment.Top };
                var drop = new Button { Content = Tr.T("panels-delete"), Padding = new Thickness(8, 2, 8, 3), IsEnabled = !done, VerticalAlignment = VerticalAlignment.Top };
                ToolTipService.SetToolTip(edit, Tr.T("panels-edit-entry"));
                ToolTipService.SetToolTip(drop, Tr.T("panels-take-entry-out-proposal"));
                Grid.SetColumn(edit, 1);
                Grid.SetColumn(drop, 2);
                row.Children.Add(labelBox);
                row.Children.Add(edit);
                row.Children.Add(drop);
                var editorHost = new Border { Visibility = Visibility.Collapsed };
                var block = new StackPanel { Spacing = 4 };
                block.Children.Add(row);
                block.Children.Add(editorHost);
                edit.Click += (_, _) =>
                {
                    if (editorHost.Visibility == Visibility.Visible)
                    {
                        editorHost.Visibility = Visibility.Collapsed;
                        editorHost.Child = null;
                        return;
                    }
                    editorHost.Child = ProposalItemEditor(item, theme, next =>
                    {
                        items[index] = next;
                        RunOverlay.SetProposalDraft(p.Id, items, panel);
                        draftGen = RunOverlay.DraftGeneration;
                        Say(note, Tr.T("panels-entry-edited-dashed-lines", ("index", index + 1)), false, theme);
                        Render();
                    }, err => Say(note, Tr.T("panels-entry", ("index", index + 1), ("err", err)), true, theme));
                    editorHost.Visibility = Visibility.Visible;
                };
                drop.Click += (_, _) =>
                {
                    items.RemoveAt(index);
                    RunOverlay.SetProposalDraft(p.Id, items, panel);
                    draftGen = RunOverlay.DraftGeneration;
                    Say(note, Tr.T("panels-one-entry-taken-out"), false, theme);
                    Render();
                };
                list.Children.Add(block);
            }
            Check();
        }

        void SyncDraft(string proposalId, object? source)
        {
            if (proposalId != p.Id || ReferenceEquals(source, panel) || done) return;
            draftGen = RunOverlay.DraftGeneration;
            items = RunOverlay.ProposalItems(p);
            Render();
        }

        panel.Loaded += (_, _) =>
        {
            RunOverlay.ProposalDraftChanged -= SyncDraft;
            RunOverlay.ProposalDraftChanged += SyncDraft;
            if (!done && draftGen != RunOverlay.DraftGeneration)
            {
                draftGen = RunOverlay.DraftGeneration;
                items = RunOverlay.ProposalItems(p);
                Render();
            }
        };
        panel.Unloaded += (_, _) =>
        {
            RunOverlay.ProposalDraftChanged -= SyncDraft;
            draftGen = RunOverlay.DraftGeneration;
        };

        async Task Review(bool yes)
        {
            busy = true;
            Check();
            Say(note, yes ? Tr.T("panels-approving") : Tr.T("panels-rejecting"), false, theme);
            try
            {
                if (submit != null)
                {
                    // The host writes it in the background and reports the outcome in its own state.
                    done = await submit(yes, items);
                    Say(note, done ? Tr.T("panels-sent-waiting-for-result") : Tr.T("panels-not-sent-what-you"), !done, theme);
                    if (done) Render();
                    return;
                }
                var map = target ?? (opened() is { } open ? await RunOverlay.MapOf(open, task) : throw new InvalidOperationException(Tr.T("panels-open-map-first")));
                var baskets = await Engine.ReviewProposalAsync(map, p, yes, items);
                done = true;
                RunOverlay.SetProposalDraft(p.Id, null, panel);
                draftGen = RunOverlay.DraftGeneration;
                if (yes) approved(baskets);
                var message = yes
                    ? Tr.T("panels-approved-proposal-added-do", ("name", name), ("count", baskets.Count))
                    : Tr.T("panels-rejected-proposal-version-won", ("name", name));
                Say(note, message, false, theme);
                if (opened() is { } currentMap)
                {
                    RunOverlay.NotifyProposalReviewed(currentMap.MapPath, RunOverlay.ProposalRelatedIds(p, items), message);
                    _ = RunOverlay.RefreshAsync(currentMap);
                }
                Render();
            }
            catch (Exception e) { Say(note, (yes ? Tr.T("panels-not-approved") : Tr.T("panels-not-rejected")) + e.Message, true, theme); }
            finally
            {
                busy = false;
                Check();
            }
        }

        async Task Load()
        {
            try
            {
                if (opened() is { } open) target = await RunOverlay.MapOf(open, task);
                else loadError = Tr.T("panels-open-map-first");
            }
            catch (Exception e)
            {
                loadError = Tr.T("panels-can-t-read-map") + e.Message;
                Say(note, loadError, true, theme);
            }
            Check();
        }

        approve.Click += async (_, _) => await Review(true);
        reject.Click += async (_, _) => await Review(false);
        reset.Click += (_, _) =>
        {
            items = RunOverlay.Items(p);
            RunOverlay.SetProposalDraft(p.Id, null, panel);
            draftGen = RunOverlay.DraftGeneration;
            Say(note, Tr.T("panels-proposal-s-original-content"), false, theme);
            Render();
        };
        Render();
        if (target == null) _ = Load();
        return panel;
    }

    // ------------------------------------------------------------------ evidence on modules

    public static (string Key, string Label)[] Formats => new[]
    {
        ("log", Tr.T("panels-log")), ("trace", Tr.T("panels-call-trace")), ("serial", Tr.T("panels-serial")), ("can", Tr.T("panels-can-capture")),
    };

    public static string FormatLabel(string key) => Formats.FirstOrDefault(f => string.Equals(f.Key, key, StringComparison.OrdinalIgnoreCase)).Label ?? key;

    /// <summary>A path inside the map's workspace, as archmap takes it: relative, with forward slashes.</summary>
    public static string? Relative(MapData map, string input, out string why)
    {
        var text = input.Trim().Trim('"');
        why = "";
        if (text.Length == 0) { why = Tr.T("panels-write-file-path-first"); return null; }
        if (Path.IsPathRooted(text))
        {
            var relative = Path.GetRelativePath(map.Repo, text);
            if (Path.IsPathRooted(relative) || relative == ".." || relative.StartsWith(".." + Path.DirectorySeparatorChar))
            {
                why = Tr.T("panels-file-must-be-in", ("repo", map.Repo));
                return null;
            }
            text = relative;
        }
        text = text.Replace('\\', '/');
        while (text.StartsWith("./", StringComparison.Ordinal)) text = text[2..];
        if (text.Length == 0) { why = Tr.T("panels-write-file-path-first"); return null; }
        if (text.Split('/').Contains("..")) { why = Tr.T("panels-path-can-t-contain"); return null; }
        return text;
    }

    /// <summary>The evidence kept on a module, newest first: where it came from, when, at which commit; each opens to its text.</summary>
    public static StackPanel EvidenceList(IReadOnlyList<ActivityEvent> rows, ElementTheme theme) =>
        EvidenceList(rows.Reverse().Select(r => (r, (TaskActivity?)null)).ToList(), theme);

    /// <summary>The evidence kept on a module (newest first), including any recorded in active task worktrees.</summary>
    public static StackPanel EvidenceList(IReadOnlyList<(ActivityEvent Row, TaskActivity? Task)> rows, ElementTheme theme)
    {
        var panel = new StackPanel { Spacing = 8 };
        if (rows.Count == 0)
        {
            panel.Children.Add(Caption(Tr.T("panels-no-evidence-attached-yet"), theme));
            return panel;
        }
        foreach (var (row, task) in rows)
        {
            var data = row.Data;
            var commit = RunOverlay.Text(data, "commit");
            var head = new StackPanel { Spacing = 4 };
            head.Children.Add(new TextBlock
            {
                Text = $"{FormatLabel(RunOverlay.Text(data, "format"))} · {RunOverlay.Text(data, "file")}",
                TextTrimming = TextTrimming.CharacterEllipsis, FontSize = 14,
            });
            head.Children.Add(Caption(Tr.T("panels-from", ("who", Who(row))) + (task != null ? Tr.T("panels-task", ("of", TaskNames.Of(task.Id))) : "") +
                $" · {Time(row.At)}" + (commit.Length > 0 ? "" : Tr.T("panels-not-known-which-commit")), theme));
            panel.Children.Add(new Expander
            {
                Header = head, HorizontalAlignment = HorizontalAlignment.Stretch, HorizontalContentAlignment = HorizontalAlignment.Stretch,
                Content = new ScrollViewer
                {
                    MaxHeight = 320, HorizontalScrollMode = ScrollMode.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
                    Content = new TextBlock
                    {
                        Text = RunOverlay.Text(data, "text"), IsTextSelectionEnabled = true, FontSize = 12,
                        FontFamily = new FontFamily("Cascadia Mono, Consolas"),
                    },
                },
            });
        }
        return panel;
    }

    /// <summary>Attaches a log, call trace, serial or CAN capture from the workspace to a module, kept with its time and commit.</summary>
    public static StackPanel AttachEvidence(Func<MapData?> opened, string module, ElementTheme theme)
    {
        var panel = new StackPanel { Spacing = 8 };
        var path = new TextBox { Header = Tr.T("panels-attach-evidence-file"), PlaceholderText = Tr.T("panels-file-in-workspace-such"), HorizontalAlignment = HorizontalAlignment.Stretch };
        var format = new ComboBox { Header = Tr.T("panels-kind"), ItemsSource = Formats.Select(f => f.Label).ToList(), SelectedIndex = 0 };
        var attach = new Button { Content = Tr.T("panels-attach") };
        var note = Caption("", theme);
        var row = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        row.Children.Add(format);
        row.Children.Add(attach);
        attach.VerticalAlignment = VerticalAlignment.Bottom;
        panel.Children.Add(path);
        panel.Children.Add(row);
        panel.Children.Add(note);
        attach.Click += async (_, _) =>
        {
            if (opened() is not { } map) { Say(note, Tr.T("panels-open-map-first"), true, theme); return; }
            if (!map.IsMod(module)) { Say(note, Tr.T("panels-map-no-longer-has", ("module", module)), true, theme); return; }
            if (Relative(map, path.Text, out var why) is not { } file) { Say(note, why, true, theme); return; }
            var kind = Formats[Math.Max(0, format.SelectedIndex)].Key;
            attach.IsEnabled = false;
            Say(note, Tr.T("panels-attaching"), false, theme);
            try
            {
                await Engine.QueryAsync(map.MapPath, ["--repo", map.Repo, "attach-evidence", "--module", module, "--format", kind, "--file", file]);
                path.Text = "";
                Say(note, Tr.T("panels-attached-refreshing-evidence-list", ("module", module)), false, theme);
                _ = RunOverlay.RefreshAsync(map);
            }
            catch (Exception e) { Say(note, Tr.T("panels-not-attached") + e.Message, true, theme); }
            finally { attach.IsEnabled = true; }
        };
        return panel;
    }

    // ------------------------------------------------------------------ step-by-step acceptance

    /// <summary>A judged check as a badge: icon and word on the tone, so a failed step never relies on red alone.</summary>
    public static Border Verdict(string result, ElementTheme theme)
    {
        var kind = result switch { "通过" => "green", "不通过" => "failed", _ => "stale" };
        var glyph = result switch { "通过" => "", "不通过" => "", _ => "" };
        var on = RunOverlay.OnTone(theme);
        var content = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 4 };
        content.Children.Add(new FontIcon { Glyph = glyph, FontSize = 12, Foreground = on });
        content.Children.Add(new TextBlock { Text = RunOverlay.ResultLabel(result), FontSize = 12, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, Foreground = on });
        return new Border
        {
            CornerRadius = new CornerRadius(12), Padding = new Thickness(8, 1, 8, 2), VerticalAlignment = VerticalAlignment.Top,
            Background = RunOverlay.Brush(kind, theme), Child = content,
        };
    }

    /// <summary>
    /// The acceptance, one row per check: each step's criteria (or the general standard for a step without criteria) and each
    /// approved map difference, with 通过, 不通过 or 无法判定 and the reason. Anything but 通过 means the delivery did not pass.
    /// </summary>
    public static StackPanel Checks(IReadOnlyList<StepJudgment> checks, ElementTheme theme, string? title = "")
    {
        var panel = new StackPanel { Spacing = 8 };
        var failed = checks.Count(c => c.Result != "通过");
        var failedSteps = checks.Any(c => c.Result != "通过" && !c.Key.StartsWith("diff/", StringComparison.Ordinal));
        if (title == "") title = Tr.T("panels-step-by-step-review");
        if (title != null) panel.Children.Add(Res.Text(title, "AppBodyStrongTextBlockStyle"));
        panel.Children.Add(failed == 0
            ? Caption(Tr.T("panels-text-3", ("count", checks.Count)), theme)
            : Caption(Tr.T("panels-items-didn-t-pass", ("count", checks.Count), ("failed", failed)) +
                (failedSteps ? Tr.T("panels-steps-didn-t-pass") : Tr.T("group-drawn-end")), theme, "SystemFillColorCriticalBrush"));
        foreach (var c in checks.OrderBy(c => c.Result switch { "不通过" => 0, "无法判定" => 1, _ => 2 }))
        {
            var row = new Grid { ColumnSpacing = 8 };
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            var text = new StackPanel { Spacing = 4 };
            text.Children.Add(new TextBlock { Text = RunOverlay.CheckLabel(c.Key), FontSize = 14, TextWrapping = TextWrapping.Wrap });
            var reason = Caption(c.Reason, theme);
            reason.IsTextSelectionEnabled = true;
            text.Children.Add(reason);
            Grid.SetColumn(text, 1);
            row.Children.Add(Verdict(c.Result, theme));
            row.Children.Add(text);
            panel.Children.Add(row);
        }
        return panel;
    }

    // ------------------------------------------------------------------ a task's map difference

    public static string AnchorStatus(string status) => status switch
    {
        "changed" => Tr.T("panels-content-changed"), "relocated" => Tr.T("panels-moved"), "missing" => Tr.T("panels-can-t-be-found"), "ambiguous" => Tr.T("panels-ambiguous-needs-confirming"),
        "unverified" => Tr.T("tasks-can-t-be-verified"), "needs_review" => Tr.T("panels-needs-another-check"), "out_of_scope" => Tr.T("panels-out-scope"), _ => status,
    };

    /// <summary>
    /// What a task changed against its base, as the map sees it: anchors that no longer verify (state and reason), the steps
    /// touched, the files outside the bounded scope (marked like a role overstepping), and new functions not on the map yet.
    /// Each new function can be taken into a step or marked as not part of the flow. Both write the task's own map, so they
    /// land with the delivery and never dirty the opened workspace; the panel reads the difference again right after.
    /// </summary>
    public static StackPanel MapDiff(TaskActivity task, ElementTheme theme)
    {
        var panel = new StackPanel { Spacing = 8 };
        var head = new Grid();
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.Children.Add(Res.Text(Tr.T("panels-map-changes"), "AppBodyStrongTextBlockStyle"));
        var again = new Button { Content = Tr.T("panels-check-again"), Padding = new Thickness(8, 2, 8, 3) };
        ToolTipService.SetToolTip(again, Tr.T("panels-work-out-again-from"));
        Grid.SetColumn(again, 1);
        head.Children.Add(again);
        var body = new StackPanel { Spacing = 8 };
        var note = Caption("", theme);
        panel.Children.Add(head);
        panel.Children.Add(Caption(Tr.T("panels-task-s-map-compared"), theme));
        panel.Children.Add(body);
        panel.Children.Add(note);
        // the task's map as last read: its steps fill the 收进步骤 menu, and its revision guards each write
        MapData? taskMap = null;
        var actions = new List<(Control Button, bool Available)>();
        var busy = false;

        void SetBusy(bool on)
        {
            busy = on;
            again.IsEnabled = !on;
            foreach (var (button, available) in actions) button.IsEnabled = !on && available;
        }

        void Show(MapDifference diff)
        {
            body.Children.Clear();
            actions.Clear();
            body.Children.Add(Caption(diff.Anchors.Count == 0 ? Tr.T("panels-code-locations-all-still") : Tr.T("panels-changed-code-locations", ("count", diff.Anchors.Count)), theme));
            foreach (var a in diff.Anchors)
            {
                var detail = string.Join(Tr.T("list-sep"), a.Flags.Select(f => f switch
                {
                    "body_changed" => Tr.T("panels-implementation-changed"), "signature_changed" => Tr.T("panels-signature-changed"),
                    "relations_changed" => Tr.T("panels-calls-changed"), "moved" => Tr.T("panels-moved-2"), _ => "",
                }).Where(x => x.Length > 0));
                var why = string.Join(Tr.T("assembly-warning-sep"), new[] { detail, a.Reason }.Where(x => !string.IsNullOrWhiteSpace(x)));
                var line = Caption(Tr.T("panels-text-4", ("ownerId", a.OwnerId), ("anchorId", (string.IsNullOrEmpty(a.AnchorId) ? "" : " · " + a.AnchorId)), ("anchorStatus", AnchorStatus(a.Status))) +
                    (why.Length > 0 ? $" · {why}" : ""), theme, "SystemFillColorCautionBrush");
                line.IsTextSelectionEnabled = true;
                body.Children.Add(line);
            }
            if (diff.Touched.Count > 0) body.Children.Add(Caption(Tr.T("panels-steps-modules-changed") + string.Join(Tr.T("list-sep"), diff.Touched), theme));
            if (diff.OutOfScope.Count > 0)
            {
                var beyond = Caption(Tr.T("panels-out-scope-these-files", ("join", string.Join("、", diff.OutOfScope))), theme, "SystemFillColorCriticalBrush");
                beyond.IsTextSelectionEnabled = true;
                body.Children.Add(beyond);
            }
            body.Children.Add(Caption(diff.NewFunctions.Count == 0 ? Tr.T("panels-no-new-functions-off") : Tr.T("panels-new-functions-off-map", ("count", diff.NewFunctions.Count)), theme));
            foreach (var code in diff.NewFunctions) body.Children.Add(NewFunction(code));
        }

        StackPanel NewFunction(string code)
        {
            var row = new StackPanel { Spacing = 4 };
            row.Children.Add(new TextBlock
            {
                Text = code, FontFamily = new FontFamily("Cascadia Mono, Consolas"), FontSize = 12, TextWrapping = TextWrapping.Wrap,
                IsTextSelectionEnabled = true,
            });
            var menu = new MenuFlyout();
            foreach (var s in taskMap?.Stages ?? [])
            {
                if (s.Nodes.Count == 0) continue;
                var sub = new MenuFlyoutSubItem { Text = $"{s.Id} {s.Name}" };
                foreach (var n in s.Nodes)
                {
                    var item = new MenuFlyoutItem { Text = $"{n.Id} {n.Title}" };
                    var step = n.Id;
                    item.Click += async (_, _) => await Classify(code, step);
                    sub.Items.Add(item);
                }
                menu.Items.Add(sub);
            }
            var canInclude = menu.Items.Count > 0;
            var into = new DropDownButton { Content = Tr.T("panels-into-step"), Flyout = menu, Padding = new Thickness(8, 2, 8, 3), IsEnabled = !busy && canInclude };
            ToolTipService.SetToolTip(into, Tr.T("panels-write-function-into-chosen"));
            var outside = new Button { Content = Tr.T("panels-not-part-flow"), Padding = new Thickness(8, 2, 8, 3), IsEnabled = !busy };
            ToolTipService.SetToolTip(outside, Tr.T("panels-mark-as-not-part"));
            outside.Click += async (_, _) => await Classify(code, null);
            actions.Add((into, canInclude));
            actions.Add((outside, true));
            var buttons = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
            buttons.Children.Add(into);
            buttons.Children.Add(outside);
            row.Children.Add(buttons);
            return row;
        }

        async Task Classify(string code, string? step)
        {
            if (busy) return;
            SetBusy(true);
            Say(note, step == null ? Tr.T("panels-marking-as-not-part", ("code", code)) : Tr.T("panels-adding", ("code", code), ("step", step)), false, theme);
            try
            {
                // read the task's map again first: each write must name the revision it was made against
                var map = await Engine.LoadAsync(task.Map, CancellationToken.None, task.Repo);
                var diff = await Engine.ClassifyAsync(task, map, code, step);
                taskMap = map;
                Show(diff);
                Say(note, step == null ? Tr.T("panels-marked-as-not-part", ("code", code))
                    : Tr.T("panels-added-s-in-task", ("step", step), ("code", code)), false, theme);
            }
            catch (Exception e) { Say(note, Tr.T("panels-not-written-task-s") + e.Message, true, theme); }
            finally { SetBusy(false); }
        }

        async Task Load()
        {
            if (busy) return;
            SetBusy(true);
            Say(note, Tr.T("panels-checking-task-worktree"), false, theme);
            try
            {
                taskMap = await Engine.LoadAsync(task.Map, CancellationToken.None, task.Repo);
                Show(await Engine.DifferenceAsync(task.Map, task.Repo, task.Base));
                Say(note, "", false, theme);
            }
            catch (Exception e) { Say(note, Tr.T("panels-couldn-t-read-map") + e.Message, true, theme); }
            finally { SetBusy(false); }
        }

        again.Click += async (_, _) => await Load();
        _ = Load();
        return panel;
    }
}
