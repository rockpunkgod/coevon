using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using System.Text.Json;

namespace ArchMap.Views;

public sealed partial class GuideView
{
    sealed record Editor(string Key, string Name, bool Detected, string? Config, bool Hook, string Rules);
    sealed record Setup(bool Changed, string? Backup);
    sealed record EditorScope(string[]? Files, string[]? Clients, bool Stale);

    async Task<bool> OpenEditors()
    {
        if (project is not { } map) return false;
        try
        {
            var raw = await Engine.QueryAsync(map.MapPath, ["--repo", map.Repo, "connect"]);
            if (project != map) return false;
            var editors = raw.GetProperty("clients").Deserialize<List<Editor>>(HostClient.Json)!;
            var available = editors.Where(e => e.Detected).ToList();
            var saved = raw.GetProperty("scope").Deserialize<EditorScope>(HostClient.Json);
            var installed = raw.GetProperty("installed").GetBoolean();
            var capable = available.Where(e => e.Hook).ToList();
            var data = guide;
            var selected = chosen.Order().ToArray();
            var selection = data?.Scope(chosen);
            bool canProtect = data?.Revision == map.Doc.Revision && selection is { EmptyGroup: false, Files.Count: > 0 } && capable.Count > 0;
            var tools = string.Join(Tr.T("list-sep"), available.Select(e => e.Name));
            var files = available.Select(e => e.Rules).DefaultIfEmpty("AGENTS.md").Distinct();
            var summary = Kit.Column(6,
                Kit.Strong(tools.Length == 0 ? Tr.T("guide-agent-fallback") : tools),
                Kit.Hint(Tr.T("guide-agent-intro")));
            var protect = new CheckBox { IsEnabled = canProtect, Content = Tr.T("guide-agent-protect") };
            AutomationProperties.SetAutomationId(protect, "GuideEditorProtect");
            if (saved != null)
            {
                var names = (saved.Clients ?? []).Select(k => editors.FirstOrDefault(e => e.Key == k)?.Name ?? k);
                summary.Children.Add(Kit.Tone(saved.Stale ? "warn" : null,
                    saved.Stale ? Tr.T("guide-agent-stale") : Tr.T("guide-agent-saved-scope",
                        ("tools", string.Join(Tr.T("list-sep"), names)), ("count", saved.Files?.Length ?? 0))));
            }
            if (capable.Count > 0)
            {
                summary.Children.Add(protect);
                if (canProtect && data != null)
                {
                    string names = string.Join(Tr.T("list-sep"), selected.Take(3).Select(data.Name));
                    if (selected.Length > 3) names += "…";
                    summary.Children.Add(Kit.Tone("accent", Tr.T("guide-picked", ("names", names))));
                }
                summary.Children.Add(Kit.Hint(canProtect
                    ? Tr.T("guide-agent-limit", ("tools", string.Join(Tr.T("list-sep"), capable.Select(e => e.Name))), ("count", selection!.Files.Count))
                    : Tr.T("guide-agent-select")));
            }
            var mcp = new CheckBox { Content = Tr.T("guide-agent-mcp") };
            AutomationProperties.SetAutomationId(mcp, "GuideEditorMcp");
            var pick = new ComboBox { ItemsSource = available.Select(e => e.Name).ToList(),
                SelectedIndex = available.Count > 0 ? 0 : -1, IsEnabled = false,
                HorizontalAlignment = HorizontalAlignment.Stretch, Header = Tr.T("guide-editor-pick") };
            var note = Kit.Hint("");
            void Describe()
            {
                pick.IsEnabled = mcp.IsChecked == true;
                note.Text = !pick.IsEnabled || pick.SelectedIndex < 0 ? "" :
                    Tr.T(available[pick.SelectedIndex].Key == "windsurf" ? "guide-global" : "guide-agent-project-mcp");
            }
            pick.SelectionChanged += (_, _) => Describe();
            mcp.Checked += (_, _) => Describe();
            mcp.Unchecked += (_, _) => Describe();
            var extra = Kit.Disclosure(Tr.T("guide-details"), () =>
            {
                var details = Kit.Column(8, Kit.Selectable(Kit.Mono(map.Repo)),
                    Kit.Selectable(Kit.Mono(string.Join(" · ", files) + "\n.coevon/local/cli.json")),
                    Kit.Selectable(Kit.Mono("coevon entry\ncoevon blast <ID>\ncoevon slice <file>:15-35")));
                if (saved?.Files is { Length: > 0 } active)
                    Kit.Fill(details, Kit.Strong(Tr.T("guide-agent-current")), Kit.Selectable(Kit.Mono(string.Join("\n", active))));
                if (canProtect)
                {
                    Kit.Fill(details, Kit.Strong(Tr.T("guide-agent-protect")), Kit.Selectable(Kit.Mono(string.Join("\n", selection!.Files))));
                    var settings = capable.Select(e => e.Key == "codex" ? ".codex/hooks.json" : ".claude/settings.local.json");
                    Kit.Fill(details, Kit.Hint(Tr.T("guide-agent-local-paths")), Kit.Selectable(Kit.Mono(string.Join("\n", settings))));
                }
                if (available.Count > 0) Kit.Fill(details, mcp, pick, note);
                return details;
            });
            AutomationProperties.SetAutomationId(extra, "GuideEditorDetails");
            var body = Kit.Scroll(Kit.Column(14, summary, extra));
            body.MaxHeight = 470;
            var prompt = new ContentDialog { Title = Tr.T("guide-connect"), Content = body,
                DefaultButton = ContentDialogButton.Primary,
                PrimaryButtonText = Tr.T("guide-agent-apply"),
                SecondaryButtonText = saved != null ? Tr.T("guide-agent-off") : installed ? Tr.T("guide-agent-remove") : "",
                CloseButtonText = Tr.T("group-cancel") };
            var result = await shell.ShowDialog(prompt);
            if (result == ContentDialogResult.None || project != map) return false;
            List<string> args = ["--repo", map.Repo, "init", "--agents", "--expected", map.Doc.Revision];
            if (result == ContentDialogResult.Secondary)
            {
                var remove = saved == null;
                var label = Tr.T(remove ? "guide-agent-remove" : "guide-agent-off");
                if (!await shell.Confirm(label, Tr.T(remove ? "guide-agent-remove-note" : "guide-agent-off-note"), label) || project != map) return false;
                args.Add(remove ? "--remove" : "--unprotect");
                await Engine.QueryAsync(map.MapPath, args);
                shell.ShowMessage(Tr.T("guide-agent-removed"));
                return true;
            }
            foreach (var editor in available) args.Add("--client=" + editor.Key);
            if (protect.IsChecked == true)
            {
                if (!canProtect || data == null || guide != data || !chosen.SetEquals(selected))
                {
                    shell.ShowMessage(Tr.T("guide-agent-stale"), error: true);
                    return false;
                }
                foreach (var i in selected) args.Add("--allow=" + data.Groups[i].Id);
            }
            var server = mcp.IsChecked == true && pick.SelectedIndex >= 0 ? available[pick.SelectedIndex] : null;
            if (server is { Key: "windsurf" })
            {
                if (!await shell.Confirm(Tr.T("guide-editor-save"), Tr.T("guide-global") + "\n" + server.Config,
                    Tr.T("guide-editor-save")) || project != map) return false;
            }
            else if (server != null) args.Add("--mcp=" + server.Key);
            var setup = (await Engine.QueryAsync(map.MapPath, args)).Deserialize<Setup>(HostClient.Json)!;
            var feedback = Tr.T(setup.Changed ? "guide-agent-ready" : "guide-editor-same");
            if (server is { Key: "windsurf" } && project == map)
            {
                var reply = await Engine.QueryAsync(map.MapPath, ["--repo", map.Repo, "connect", "--client", server.Key, "--apply"]);
                var access = reply.Deserialize<Setup>(HostClient.Json)!;
                if (access.Changed) feedback = Tr.T("guide-editor-saved");
                if (access.Backup != null) feedback += "\n" + Tr.T("guide-backup", ("file", access.Backup));
            }
            shell.ShowMessage(feedback);
            return true;
        }
        catch (Exception e) when (e is Engine.LoadError or JsonException or IOException or System.ComponentModel.Win32Exception)
        {
            shell.ShowMessage(e.Message, error: true);
            return false;
        }
    }
}
