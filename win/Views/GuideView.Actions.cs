using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Views;

public sealed partial class GuideView
{
    ProjectState? BoundProject()
    {
        var host = shell.Host;
        var p = host.Get<ProjectState>("project");
        return host.Connected && p != null && project is { } map && shell.Data == map &&
            MainWindow.SamePath(map.MapPath, p.Map) && MainWindow.SamePath(map.Repo, p.Repo) &&
            map.Doc.Revision == p.Revision ? p : null;
    }

    public void UpdateActions()
    {
        var ready = BoundProject() != null;
        var picked = ready && guide is { } && chosen.Count != 0;
        explain.IsEnabled = ready && guide?.Groups.Any(g => g.Ids.Count != 0) == true;
        tryIt.IsEnabled = picked && !string.IsNullOrWhiteSpace(goal.Text) && scope is { EmptyGroup: false }
            && shell.Host.Get<TodoState>("todos")?.Preparing != true;
        var canUndo = ready && Undoable().Count > 0;
        undo.IsEnabled = canUndo;
        ToolTipService.SetToolTip(undo, Tr.T(canUndo ? "guide-undo-tip" : "guide-nothing"));
    }

    async Task<bool> EnableTrial(MapData map)
    {
        if (shell.Strict) return true;
        if (!await shell.Confirm(Tr.T("guide-enable"), Tr.T("guide-enable-note"), Tr.T("guide-enable"))) return false;
        return project == map && BoundProject() != null && await shell.Ask("setExtension", new { name = "strict", on = true });
    }

    async Task AddFeature(MapData map, Guide data, int i)
    {
        if (map != project || data != guide || data.Groups[i].EvidenceOnly || data.Groups[i].ReadOnlyFile is not { } file) return;
        var p = BoundProject();
        if (p == null) { shell.ShowMessage(Tr.T("guide-stale")); return; }
        if (shell.Host.Get<ReviewState>("review") != null || shell.Host.Get<TodoState>("todos")?.Preparing == true)
        {
            shell.ShowMessage(Tr.T("guide-review-pending"));
            return;
        }
        var name = new TextBox { Header = Tr.T("modules-name-required"), Text = data.Groups[i].Title, MaxLength = 160 };
        AutomationProperties.SetAutomationId(name, "GuidePinName");
        var relative = Path.GetRelativePath(map.Repo, map.MapPath);
        var inside = !Path.IsPathRooted(relative) && !relative.StartsWith(".." + Path.DirectorySeparatorChar, StringComparison.Ordinal);
        var dialog = new ContentDialog
        {
            Title = Tr.T("guide-pin"), PrimaryButtonText = Tr.T("guide-pin"), CloseButtonText = Tr.T("group-cancel"),
            DefaultButton = ContentDialogButton.Close,
            Content = Kit.Scroll(Kit.Column(10, Kit.Selectable(Kit.Mono(file)), name, Kit.Hint(Tr.T("guide-pin-info")),
                Kit.Disclosure(Path.GetFileName(map.MapPath), () => Kit.Selectable(Kit.Mono(map.MapPath))),
                inside ? Kit.Tone("warn", Tr.T("guide-pin-inside")) : null)),
        };
        name.TextChanged += (_, _) => dialog.IsPrimaryButtonEnabled = !string.IsNullOrWhiteSpace(name.Text);
        if (await shell.ShowDialog(dialog) != ContentDialogResult.Primary || map != project || data != guide || BoundProject() == null) return;
        // Map reloads reset all grants. Keep the user's goal and make the
        // new, still locked card easy to find on the refreshed page.
        addedFile = file;
        if (await shell.Ask("addFeature", new { p.Map, p.Repo, p.Revision, file, name = name.Text.Trim() }))
        {
            if (addedFile != file) return;
            chosen.Clear();
            ShowCards();
            UpdatePlan();
            shell.ShowMessage(Tr.T("guide-pin-added"));
        }
        else if (addedFile == file) addedFile = null;
    }

    async Task<bool> StartTrial()
    {
        var p = BoundProject();
        if (project is not { } map || guide is not { } data || p == null || chosen.Count == 0) return false;
        if (shell.Host.Get<ReviewState>("review") != null)
        {
            shell.GoTo("todo");
            shell.ShowMessage(Tr.T("guide-review-pending"));
            return false;
        }
        var scope = data.Scope(chosen);
        var note = goal.Text.Trim();
        if (scope.EmptyGroup || note.Length == 0) return false;
        var groups = chosen.Order().Select(i => data.Groups[i].Id).ToArray();
        if (!await EnableTrial(map) || guide != data || BoundProject() == null) return false;
        // No saved to-do selection is reused. The ordinary checks and explicit confirmation still apply.
        if (!await shell.Ask("prepareTrial", new { p.Map, p.Repo, p.Revision, groups, scope.Files, note })) return false;
        if (project == map) shell.GoTo("todo");
        return true;
    }

    List<TaskCard> Undoable() =>
        shell.Host.Get<TasksState>("tasks")?.Cards?.Where(t => t.CanUndo && t.Attempt != null).ToList() ?? [];

    async Task<bool> Undo()
    {
        if (project is not { } map || BoundProject() == null) return false;
        var candidates = Undoable();
        if (candidates.Count == 0 || !await EnableTrial(map)) return false;
        var target = candidates[0];
        if (candidates.Count > 1)
        {
            var picker = new ComboBox { ItemsSource = candidates.Select(t => $"{TaskNames.Of(t.Id)} · {t.Id}").ToList(),
                SelectedIndex = 0, HorizontalAlignment = Microsoft.UI.Xaml.HorizontalAlignment.Stretch };
            var dialog = new ContentDialog { Title = Tr.T("guide-undo-pick"), Content = Kit.Column(10, picker, Kit.Hint(Tr.T("guide-undo-tip"))),
                PrimaryButtonText = Tr.T("guide-undo-preview"), CloseButtonText = Tr.T("group-cancel") };
            if (await shell.ShowDialog(dialog) != ContentDialogResult.Primary || picker.SelectedIndex < 0) return false;
            target = candidates[picker.SelectedIndex];
        }
        if (project != map || BoundProject() == null || !Undoable().Any(c => c.Id == target.Id && c.Attempt == target.Attempt)) return false;
        if (!await shell.Ask("openTask", new { id = target.Id }) || project != map) return false;
        shell.GoTo("tasks");
        // Prepare only. The host checks ancestry and conflicts, and requires confirmation of the actual form.
        return await shell.Ask("runTask", new { seen = new { task = target.Id, attempt = target.Attempt }, run = new { action = "prepareRevert" } });
    }

    async Task<bool> Explain(IReadOnlySet<int>? requested = null)
    {
        if (project is not { } map || guide is not { } data || BoundProject() == null) return false;
        // Asking about a locked feature must never add it to the trial.
        var topics = (requested ?? chosen).Order().ToList();
        if (topics.Count == 0)
        {
            var options = Enumerable.Range(0, data.Groups.Count).Where(i => data.Groups[i].Ids.Count != 0).ToList();
            if (options.Count == 0) return false;
            var pick = new ComboBox { ItemsSource = options.Select(data.Name).ToList(), SelectedIndex = 0,
                HorizontalAlignment = Microsoft.UI.Xaml.HorizontalAlignment.Stretch, Header = Tr.T("guide-explain-which") };
            var prompt = new ContentDialog { Title = Tr.T("guide-explain"), Content = Kit.Column(12, pick, Kit.Hint(Tr.T("guide-explain-tip"))),
                PrimaryButtonText = Tr.T("guide-draft"), CloseButtonText = Tr.T("group-cancel") };
            if (await shell.ShowDialog(prompt) != ContentDialogResult.Primary || pick.SelectedIndex < 0 ||
                project != map || guide != data || BoundProject() == null) return false;
            topics.Add(options[pick.SelectedIndex]);
        }
        var chat = shell.Host.Get<ChatState>("chat");
        if (chat == null || chat.Live != null || chat.FeedbackTo != null || chat.Files.Count > 0 || shell.HasChatDraft || chat.Draft.Length > 0)
        {
            shell.OpenChat();
            shell.ShowMessage(Tr.T("guide-keep-draft"));
            return false;
        }
        var ids = topics.SelectMany(i => data.Groups[i].Ids).Distinct().ToList();
        if (ids.Count == 0) return false;
        shell.Select(ids);
        await shell.AskAbout("Ask");
        if (project != map || guide != data || shell.Host.Get<ChatState>("chat") is not { Mode: "Ask", Live: null } state
            || state.Draft.Length > 0 || shell.HasChatDraft || state.Files.Count != 0 || !ids.ToHashSet().SetEquals(state.Steps)) return false;
        var names = string.Join(Tr.T("list-sep"), topics.Select(data.Name));
        var selected = topics.ToHashSet();
        var routes = topics.SelectMany(i => data.Groups[i].Routes).Take(8)
            .Select(r => $"{r.File}:{r.Line}  {r.Label}");
        var evidence = data.Links.Where(l => selected.Contains(l.From) || selected.Contains(l.To)).Take(12)
            .Select(l => $"{data.Name(l.From)} → {data.Name(l.To)} {l.Label}" + (l.Line > 0 ? $" ({l.File}:{l.Line})" : ""));
        // The user sees the prompt, outgoing context, model and effort before sending anything.
        return await shell.Ask("chatDraft", new { text = Tr.T("guide-prompt", ("names", names)) + "\n" + string.Join("\n", routes.Concat(evidence)) });
    }
}
