using System.Text.Json;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap;

/// <summary>
/// Putting a new project together from the repo group's modules: a step of a group repository goes to a new project
/// (made on the spot, or the last one used); on the new project's map each such step says how it is used; the assembly
/// order lists only what each module takes along and goes to any agent. Landing shows as the usual map check.
/// </summary>
public sealed partial class MainWindow
{
    string? assemblyTarget;
    bool orderAsked;
    static (string How, string Said)[] Hows => [("as_is", Tr.T("how-as-is")), ("rework", Tr.T("how-rework")), ("reference", Tr.T("how-reference"))];

    /// <summary>Whether the open map is a new project put together from modules.</summary>
    bool IsAssembly => Data?.Doc.Sources is { Count: > 0 };

    async Task AddToNewProject(IReadOnlyList<string> ids)
    {
        var current = Group?.Repos?.FirstOrDefault(r => r.Current);
        if (current == null) { ShowMessage(Tr.T("assembly-need-group"), error: true); return; }
        var steps = ids.Where(id => Data?.IsStep(id) == true).ToList();
        if (steps.Count == 0) return;
        var last = assemblyTarget is { } t && File.Exists(t) ? t : null;
        var toLast = new RadioButton { Content = last != null ? Tr.T("assembly-to-last", ("name", FolderName(last, null))) : "", IsChecked = last != null, Visibility = last != null ? Visibility.Visible : Visibility.Collapsed };
        var toNew = new RadioButton { Content = Tr.T("assembly-to-new"), IsChecked = last == null };
        var name = new TextBox { PlaceholderText = Tr.T("assembly-name-placeholder") };
        AutomationProperties.SetName(name, Tr.T("assembly-name"));
        var dialog = new ContentDialog
        {
            Title = Tr.T("assembly-add-title", ("steps", Data!.Label(steps))), PrimaryButtonText = Tr.T("assembly-add-do"), CloseButtonText = Tr.T("assembly-cancel"), DefaultButton = ContentDialogButton.Primary,
            Content = Kit.Column(10, Kit.Hint(Tr.T("assembly-add-said")), toLast, toNew, name),
        };
        if (await ShowDialog(dialog) != ContentDialogResult.Primary) return;
        var target = toLast.IsChecked == true ? last : null;
        try
        {
            if (target == null)
            {
                if (await PickRepoAsync() is not { Length: > 0 } folder) return;
                target = (await Host.CallAsync("newProject", new { folder, name = name.Text.Trim() })).GetProperty("map").GetString();
            }
            if (target == null) return;
            var added = new List<string>();
            var warnings = new List<string>();
            foreach (var step in steps)
            {
                var reply = await Host.CallAsync("addToProject", new { map = target, repo = current.Name, step });
                var id = reply.GetProperty("id").GetString() ?? "";
                added.Add(id);
                // Said before any order is written: a file another module brings too, a different language.
                if (reply.TryGetProperty("conflicts", out var clashes))
                    foreach (var c in clashes.EnumerateArray())
                        warnings.Add(Tr.T("assembly-same-file", ("id", id), ("with", Str(c, "with")), ("file", Str(c, "file"))));
                if (Str(reply, "language") is { Length: > 0 } language) warnings.Add(Tr.T("assembly-step-warning", ("id", id), ("said", language)));
            }
            assemblyTarget = target;
            SaveWindow();
            _ = RefreshTray();
            if (warnings.Count > 0) ShowMessage(Tr.T("assembly-added-warn", ("project", FolderName(target, null)), ("steps", string.Join(Tr.T("list-sep"), added)), ("warnings", string.Join(Tr.T("assembly-warning-sep"), warnings))), error: true);
            else ShowMessage(Tr.T("assembly-added", ("project", FolderName(target, null)), ("steps", string.Join(Tr.T("list-sep"), added))));
        }
        catch (HostClient.HostError e) { ShowMessage(e.Message, error: true); }
    }

    /// <summary>How a planned step is used, and what to add and take out.</summary>
    async Task EditPlan(string id)
    {
        if (Data?.ById.GetValueOrDefault(id) is not { From: { } from } step || mapPath == null) return;
        var how = new ComboBox { Header = Tr.T("assembly-how"), MinWidth = 200 };
        foreach (var (_, said) in Hows) how.Items.Add(said);
        how.SelectedIndex = Math.Max(0, Array.FindIndex(Hows, h => h.How == (step.Plan?.How ?? "as_is")));
        var add = new TextBox { Header = Tr.T("assembly-add"), Text = step.Plan?.Add ?? "", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 64 };
        var remove = new TextBox { Header = Tr.T("assembly-remove"), Text = step.Plan?.Remove ?? "", AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 64 };
        // What it takes along, function by function: untick one to leave it out (the order says to drop calls to it).
        var dropped = new HashSet<string>(step.Plan?.Drop ?? []);
        var functions = new StackPanel { Spacing = 2 };
        var functionsHint = Kit.Hint(Tr.T("assembly-reading"));
        AutomationLive(functionsHint);
        var keep = new List<(string Key, CheckBox Box)>();
        var dialog = new ContentDialog
        {
            Title = Tr.T("assembly-plan-title", ("id", id), ("title", step.Title)), PrimaryButtonText = Tr.T("assembly-save"), CloseButtonText = Tr.T("assembly-cancel"), DefaultButton = ContentDialogButton.Primary,
            Content = new ScrollViewer
            {
                MaxHeight = 560,
                Content = Kit.Column(10, Kit.Hint(Tr.T("assembly-from", ("source", from.Source), ("step", from.Step), ("commit", from.Commit[..Math.Min(10, from.Commit.Length)]))), how, add, remove,
                    Kit.Strong(Tr.T("assembly-functions")), functionsHint, functions),
            },
        };
        dialog.Opened += async (_, _) =>
        {
            var took = await TakeAlong(from.Source, from.Step);
            if (took is not { State: "ready" })
            {
                functionsHint.Text = took?.Problem ?? Tr.T("assembly-cannot");
                return;
            }
            functionsHint.Text = Tr.T("assembly-took", ("files", took.Files), ("lines", took.Lines)) + (took.Needs is { Count: > 0 } needs ? Tr.T("assembly-took-needs", ("steps", string.Join(Tr.T("list-sep"), needs))) : "")
                + Tr.T("assembly-took-end");
            foreach (var f in took.Functions ?? [])
            {
                var key = $"{f.File}:{f.Name}";
                var box = new CheckBox { Content = Tr.T("assembly-function", ("file", f.File), ("name", f.Name), ("from", f.Line.ToString()), ("to", f.EndLine.ToString())), IsChecked = !dropped.Contains(key), MinWidth = 0 };
                AutomationProperties.SetName(box, Tr.T("assembly-keep", ("name", f.Name)));
                keep.Add((key, box));
                functions.Children.Add(box);
            }
        };
        if (await ShowDialog(dialog) != ContentDialogResult.Primary) return;
        // Only what was shown can be changed; what was left out before and not shown stays left out.
        var drop = keep.Count > 0 ? keep.Where(k => k.Box.IsChecked != true).Select(k => k.Key).ToList() : [.. dropped];
        await Ask("setPlan", new { map = mapPath, step = id, how = Hows[Math.Max(0, how.SelectedIndex)].How, add = add.Text, remove = remove.Text, drop });
        _ = RefreshTray();
    }

    /// <summary>Asks for the assembly order; it is copied when written (seconds: each source's code is read).</summary>
    async Task CopyAssemblyOrder()
    {
        if (mapPath == null) return;
        orderAsked = true;
        if (await Ask("assemblyOrder", new { map = mapPath })) ShowMessage(Tr.T("assembly-writing"));
        else orderAsked = false;
    }

    string sourcesSaid = "";

    public bool ShowsTakeAlong => (Group?.Repos?.Count ?? 0) >= 2 || assemblyTarget != null;

    public async Task<TakePreviewState?> TakeAlong(string? repo, string step)
    {
        var key = $"{repo ?? ""}|{step}";
        TakePreviewState? now;
        try { now = (await Host.CallAsync("takePreview", new { repo, step })).Deserialize<TakePreviewState>(HostClient.Json); }
        catch (HostClient.HostError) { return null; }
        if (now?.State != "reading" || repo == null) return now;
        var done = new TaskCompletionSource<TakePreviewState?>();
        void Arrived(string scope)
        {
            if (scope != "takePreview") return;
            var v = Host.Get<TakePreviewState>("takePreview");
            if (v?.Key == key && v.State != "reading") done.TrySetResult(v);
        }
        Host.Changed += Arrived;
        try { return await done.Task.WaitAsync(TimeSpan.FromMinutes(2)); }
        catch (TimeoutException) { return null; }
        finally { Host.Changed -= Arrived; }
    }

    void AssemblyChanged()
    {
        var made = Host.Get<AssemblyState>("assembly");
        // Nothing should change a source repository while the new project is put together; if something does, say so
        // at once, once for each new change.
        var changed = made?.SourcesChanged ?? [];
        var said = string.Join(Tr.T("assembly-warning-sep"), changed.Select(c => c.Files.Count > 3
            ? Tr.T("assembly-source-more", ("name", c.Name), ("files", string.Join(Tr.T("list-sep"), c.Files.Take(3))), ("count", c.Files.Count))
            : Tr.T("assembly-source-files", ("name", c.Name), ("files", string.Join(Tr.T("list-sep"), c.Files)))));
        if (said != sourcesSaid)
        {
            sourcesSaid = said;
            if (said.Length > 0) ShowMessage(Tr.T("assembly-source-changed", ("said", said)), error: true);
        }
        if (!orderAsked || made == null || made.State == "writing") return;
        orderAsked = false;
        if (made.State == "ready" && made.Text != null)
        {
            CopyText(made.Text, Tr.T("assembly-copied"));
            // The order's files become its scope: the changes page tells apart what falls outside it.
            if (made.Files is { Count: > 0 } files) _ = Quietly("orderScope", new { files, label = Tr.T("assembly-order-label") });
        }
        else ShowMessage(made.Problem ?? Tr.T("assembly-not-written"), error: true);
    }

    /// <summary>On a new project's map, the project menu offers the assembly order first.</summary>
    void FillAssembly()
    {
        if (!IsAssembly) return;
        var copy = new MenuFlyoutItem { Text = Tr.T("assembly-copy"), Icon = new FontIcon { Glyph = "\uE8C8" } };
        ToolTipService.SetToolTip(copy, Tr.T("assembly-copy-tip"));
        copy.Click += (_, _) => _ = CopyAssemblyOrder();
        ProjectMenu.Items.Add(copy);
        ProjectMenu.Items.Add(new MenuFlyoutSeparator());
    }
}
